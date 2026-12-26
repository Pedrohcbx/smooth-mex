// A paired iPhone, by way of its Shortcuts. See `docs/IPHONE.md`.
import os from "node:os";
import { type Integration, Refused, type Smooth } from "../integration.ts";
import { Devices } from "../iphone/devices.ts";
import { address, PORT, Server, tailscale } from "../iphone/server.ts";
import type { Args } from "../protocol.ts";

/** Tailscale comes and goes, and nobody tells us. */
const LOOK = 60_000;
const PATIENCE = 5000;
/** Somebody who keeps trying is told about once in this time. */
const QUIET = 60_000;

export class IPhone implements Integration {
  #folder: string;
  #smooth: Smooth | undefined;
  #devices = new Devices(Date.now);
  #server: Server | undefined;
  #ip: string | undefined;
  #waits = new Map<number, (a: Args) => void>();
  #next = 1;
  #refused = 0;
  #missing = false;
  #over: NodeJS.Timeout | undefined;

  constructor(folder: string) {
    this.#folder = folder;
  }

  async start(smooth: Smooth, gone: AbortSignal): Promise<void> {
    this.#smooth = smooth;
    if (!this.#folder) throw new Refused("no-folder");
    smooth.state("connecting");
    this.#devices.load(await smooth.secret.get("devices"));
    if (gone.aborted) return;
    this.#show();
    const timer = setInterval(() => void this.#look(), LOOK);
    gone.addEventListener("abort", () => {
      clearInterval(timer);
      clearTimeout(this.#over);
      this.#stop();
      this.#smooth = undefined;
    });
    await this.#look();
  }
  act(action: string, args: Args): void {
    switch (action) {
      case "answer":
        this.#waits.get(Number(args["id"]))?.(args);
        return;
      case "pair": {
        if (!this.#ip) throw new Refused("no-tailscale");
        const code = this.#devices.invite();
        this.#smooth?.data({ pair: JSON.stringify({ url: `http://${this.#ip}:${PORT}`, code }) });
        clearTimeout(this.#over);
        this.#over = setTimeout(() => this.#uninvite(), this.#devices.inviting);
        return;
      }
      case "stop-pairing":
        return this.#uninvite();
      case "forget":
        if (this.#devices.forget(String(args["id"]))) this.#changed();
        return;
      default:
        throw new Refused("unknown-action");
    }
  }

  #uninvite(): void {
    this.#devices.uninvite();
    clearTimeout(this.#over);
    this.#smooth?.data({ pair: "" });
  }
  #changed(): void {
    const s = this.#smooth;
    this.#devices.list.length ? s?.secret.set("devices", this.#devices.save()) : s?.secret.delete("devices");
    this.#show();
  }
  #show(): void {
    this.#smooth?.data({ devices: this.#devices.list.map(d => ({ id: d.id, name: d.name })) });
  }
  #stop(): void {
    this.#server?.close();
    this.#server = this.#ip = undefined;
  }
  async #look(): Promise<void> {
    const ip = address(os.networkInterfaces());
    if (ip === this.#ip && (ip || this.#server)) return;
    if (this.#ip) this.#uninvite();
    this.#stop();
    if (!ip) {
      if (!this.#missing) this.#smooth?.state("connecting", "no-tailscale");
      this.#missing = true;
      return;
    }
    this.#missing = false;
    const server = new Server({
      devices: this.#devices,
      folder: this.#folder,
      now: Date.now,
      near: tailscale,
      ask: (what, device, more) => this.#ask(what, device, more),
      tell: (what, device, more) => {
        if (what === "refused") {
          if (Date.now() - this.#refused < QUIET) return;
          this.#refused = Date.now();
        }
        this.#smooth?.data({ do: what, id: 0, device, ...more });
      },
      changed: () => {
        this.#uninvite();
        this.#changed();
      },
    });
    [this.#server, this.#ip] = [server, ip];
    try {
      await server.listen(ip, PORT);
      // Switched off, or the address changed, while it was opening.
      if (this.#server !== server) return server.close();
      this.#smooth?.state("ready");
    } catch (e) {
      if (this.#server !== server) return;
      this.#stop();
      this.#smooth?.state("error", (e as NodeJS.ErrnoException).code === "EADDRINUSE" ? "port-in-use" : "failed");
    }
  }
  #ask(what: string, device: string, more?: Args): Promise<string> {
    return new Promise((done, fail) => {
      const id = this.#next++;
      const over = () => {
        clearTimeout(timer);
        this.#waits.delete(id);
      };
      const timer = setTimeout(() => {
        over();
        fail(new Refused("no-answer"));
      }, PATIENCE);
      this.#waits.set(id, a => {
        over();
        a["ok"] === true ? done(String(a["text"] ?? "")) : fail(new Refused(String(a["text"] ?? "failed")));
      });
      this.#smooth?.data({ do: what, id, device, ...more });
    });
  }
}
