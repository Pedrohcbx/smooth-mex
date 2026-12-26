// What a paired phone may ask, and nothing else. It answers only on the address of this computer in the user's own Tailscale
// network, which encrypts everything on the way.
import { createReadStream } from "node:fs";
import http from "node:http";
import type { AddressInfo } from "node:net";
import type { NetworkInterfaceInfo } from "node:os";
import { Refused } from "../integration.ts";
import { type Args, isObject, MAX } from "../protocol.ts";
import { type Devices, Limit } from "./devices.ts";
import { Folder, newest } from "./folder.ts";
import { boundary, files } from "./form.ts";

export const PORT = 41780;
const POWER = ["lock", "sleep", "restart", "shut-down", "cancel"];
const MUSIC = ["toggle", "next", "previous"];
/** Room for the rest of the message to Smooth. */
const TEXT = MAX - 1024;

/** 100.64.0.0/10, which Tailscale takes its addresses from. */
export function tailscale(ip: string): boolean {
  const m = /^(?:::ffff:)?100\.(\d{1,3})\.\d{1,3}\.\d{1,3}$/.exec(ip);
  return m !== null && Number(m[1]) >= 64 && Number(m[1]) <= 127;
}
/** Some providers use the same addresses, so the name has to fit, too. */
export function address(all: { [name: string]: NetworkInterfaceInfo[] | undefined }): string | undefined {
  for (const [name, list] of Object.entries(all)) {
    const a = /^tailscale/i.test(name) && list?.find(a => a.family === "IPv4" && tailscale(a.address));
    if (a) return a.address;
  }
  return undefined;
}

export interface Host {
  devices: Devices;
  folder: string;
  now(): number;
  /** Is this somebody we listen to at all? */
  near(ip: string): boolean;
  /** Smooth does it, and may answer with a text. Throws a `Refused` if it does not. */
  ask(what: string, device: string, more?: Args): Promise<string>;
  /** Something for Smooth to write down and to show. */
  tell(what: string, device: string, more?: Args): void;
  /** The list of phones has changed. */
  changed(): void;
}

const STATUS: { [code: string]: number } = {
  "too-large": 413,
  "no-room": 507,
  "switched-off": 403,
  "nothing-there": 404,
  "not-a-text": 404,
  "wrong-request": 400,
  "no-answer": 504,
};
/** For the message a shortcut shows. In Portuguese, as the shortcuts in the guide are. */
const WORDS: { [code: string]: string } = {
  "too-large": "Grande demais",
  "no-room": "Pouco espaço no disco do PC",
  "switched-off": "Isso está desligado nas configurações do Smooth",
  "nothing-there": "Não há nada para buscar",
  "not-a-text": "O último item copiado não é um texto",
  "wrong-request": "Pedido errado. Confira o atalho",
  "no-answer": "O Smooth não respondeu",
  failed: "Não deu certo",
};

export class Server {
  #host: Host;
  #http: http.Server;
  #wrong: Limit;
  #often: Limit;

  constructor(host: Host) {
    this.#host = host;
    this.#wrong = new Limit(10, host.now);
    this.#often = new Limit(120, host.now, 60_000);
    this.#http = http.createServer({ maxHeaderSize: 8192, headersTimeout: 10_000, requestTimeout: 30 * 60_000, keepAliveTimeout: 5000 }, (q, a) => void this.#take(q, a));
    this.#http.maxConnections = 16;
    // Nobody on the other side for a minute.
    this.#http.setTimeout(60_000);
  }
  listen(ip: string, port: number): Promise<number> {
    return new Promise((done, fail) => {
      this.#http.once("error", fail);
      this.#http.listen({ host: ip, port, exclusive: true }, () => {
        this.#http.off("error", fail);
        this.#http.on("error", () => {});
        done((this.#http.address() as AddressInfo).port);
      });
    });
  }
  close(): void {
    this.#http.close();
    this.#http.closeAllConnections();
  }

  async #take(q: http.IncomingMessage, a: http.ServerResponse): Promise<void> {
    a.setHeader("Cache-Control", "no-store");
    a.setHeader("X-Content-Type-Options", "nosniff");
    a.on("error", () => {});
    const from = q.socket.remoteAddress ?? "";
    const say = (status: number, text: string, type = "text/plain") => {
      // What is still on its way is not wanted any more.
      if (!q.complete) a.setHeader("Connection", "close");
      a.writeHead(status, { "Content-Type": `${type}; charset=utf-8` }).end(text);
    };
    if (!this.#host.near(from)) return void q.socket.destroy();
    // Browsers say where a page is from. No page has any business here.
    if (q.headers.origin !== undefined) return say(403, "Não");
    if (this.#wrong.full(from) || this.#often.full(from)) return say(429, "Tentativas demais. Espere alguns minutos");
    this.#often.add(from);
    try {
      const what = `${q.method} ${q.url}`;
      if (what === "POST /pair") return await this.#pair(q, from, say);
      const device = this.#host.devices.find(q.headers.authorization);
      if (!device) {
        this.#wrong.add(from);
        this.#host.tell("refused", "");
        return say(401, "Este iPhone não está pareado");
      }
      const text = await this.#run(what, device.name, q, a);
      if (text !== undefined) say(200, text);
    } catch (e) {
      const code = e instanceof Refused ? e.code : "failed";
      if (a.headersSent) return void a.destroy();
      say(STATUS[code] ?? 500, WORDS[code] ?? WORDS["failed"]!);
    }
  }

  async #pair(q: http.IncomingMessage, from: string, say: (s: number, t: string, type?: string) => void): Promise<void> {
    const code = q.headers["x-smooth-code"];
    const body = await json(q, 1024);
    const made = typeof code === "string" ? this.#host.devices.join(code, body["name"]) : undefined;
    if (!made) {
      this.#wrong.add(from);
      this.#host.tell("refused", "");
      return say(401, "O código não vale mais. Gere outro no Smooth");
    }
    this.#host.changed();
    this.#host.tell("paired", made.device.name);
    say(200, JSON.stringify({ url: `http://${q.socket.localAddress?.replace(/^::ffff:/, "")}:${q.socket.localPort}`, auth: `Bearer ${made.token}` }), "application/json");
  }

  /** The text to answer with, or nothing if the answer has been given. */
  async #run(what: string, device: string, q: http.IncomingMessage, a: http.ServerResponse): Promise<string | undefined> {
    const h = this.#host;
    const [, music] = /^POST \/music\/([a-z]+)$/.exec(what) ?? [];
    if (music && MUSIC.includes(music)) return h.ask(`music-${music}`, device);
    const [, power] = /^POST \/power\/([a-z-]+)$/.exec(what) ?? [];
    if (power && POWER.includes(power)) return h.ask(`power-${power}`, device);
    switch (what) {
      case "GET /hello":
        return "Conectado ao Smooth";
      case "GET /clip":
        return h.ask("clip-get", device);
      case "POST /clip": {
        const { text } = await json(q, TEXT * 2);
        if (typeof text !== "string" || !text) throw new Refused("wrong-request");
        if (Buffer.byteLength(JSON.stringify(text)) > TEXT) throw new Refused("too-large");
        return h.ask("clip-set", device, { text });
      }
      case "POST /battery": {
        // Shortcuts sends a number as a number or as a text, by the kind of the field. Some languages write it with a comma.
        const b = await json(q, 1024);
        const level = Math.round(Number(String(b["level"]).replace(",", ".").replace("%", "")));
        if (!(level >= 0 && level <= 100) || b["level"] === "" || b["level"] === undefined) throw new Refused("wrong-request");
        return h.ask("battery", device, { level });
      }
      case "POST /file":
        return this.#files(q, device);
      case "GET /file": {
        const f = await newest(h.folder);
        if (!f) throw new Refused("nothing-there");
        const s = createReadStream(f.path);
        await new Promise((done, fail) => s.once("open", done).once("error", fail));
        a.writeHead(200, {
          "Content-Type": "application/octet-stream",
          "Content-Length": f.size,
          "Content-Disposition": `attachment; filename="${f.name.replace(/[^ -~]|["\\%]/g, "_")}"; filename*=UTF-8''${encodeURIComponent(f.name).replace(/['()*]/g, c => "%" + c.charCodeAt(0).toString(16))}`,
        });
        s.on("error", () => a.destroy());
        a.on("close", () => s.destroy());
        s.pipe(a);
        h.tell("file-get", device);
        return undefined;
      }
      default:
        throw new Refused("wrong-request");
    }
  }
  async #files(q: http.IncomingMessage, device: string): Promise<string> {
    const word = boundary(q.headers["content-type"]);
    if (!word) throw new Refused("wrong-request");
    const to = new Folder(this.#host.folder);
    // Unknown while it is sent in pieces; then what has arrived is counted.
    await to.room(Number(q.headers["content-length"] ?? 0) || 0);
    let n = 0;
    try {
      n = await files(q, word, to);
    } catch (e) {
      await to.drop();
      throw e instanceof Error && e.message === "form" ? new Refused("wrong-request") : e;
    }
    if (!n) throw new Refused("wrong-request");
    this.#host.tell("file-put", device, { count: n });
    return n === 1 ? "Arquivo enviado" : `${n} arquivos enviados`;
  }
}

async function json(q: http.IncomingMessage, most: number): Promise<{ [k: string]: unknown }> {
  const parts: Buffer[] = [];
  let n = 0;
  for await (const b of q) {
    n += b.length;
    if (n > most) throw new Refused("too-large");
    parts.push(b);
  }
  let v: unknown;
  try {
    v = JSON.parse(Buffer.concat(parts).toString("utf8"));
  } catch {}
  if (!isObject(v)) throw new Refused("wrong-request");
  return v;
}
