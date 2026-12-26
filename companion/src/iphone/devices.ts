// Who may come in. A phone gets a long random token once; only its hash is kept, so that nobody can read tokens here.
import { createHash, randomBytes, timingSafeEqual } from "node:crypto";
import { isObject } from "../protocol.ts";

export interface Device {
  id: string;
  name: string;
  hash: string;
}
const MANY = 8;
const PAIRING = 5 * 60_000;
const TRIES = 5;
const WINDOW = 10 * 60_000;

const sha = (t: string) => createHash("sha256").update(t).digest();
const plain = (v: unknown): string => (typeof v === "string" ? v.replace(/[\p{C}\p{Zl}\p{Zp}]+/gu, " ").trim().slice(0, 40) : "") || "iPhone";

export class Devices {
  list: Device[] = [];
  #pairing: { hash: Buffer; until: number; tries: number } | undefined;
  #now: () => number;
  constructor(now: () => number) {
    this.#now = now;
  }

  load(text: string | null): void {
    let v: unknown;
    try {
      v = JSON.parse(text ?? "[]");
    } catch {
      v = [];
    }
    const good = (d: unknown): d is Device => isObject(d) && typeof d["id"] === "string" && typeof d["name"] === "string" && /^[0-9a-f]{64}$/.test(String(d["hash"]));
    this.list = (Array.isArray(v) ? v : []).filter(good).slice(0, MANY);
  }
  save = (): string => JSON.stringify(this.list);

  /** A code that lets one phone in, for five minutes. */
  invite(): string {
    const code = randomBytes(20).toString("base64url");
    this.#pairing = { hash: sha(code), until: this.#now() + PAIRING, tries: TRIES };
    return code;
  }
  uninvite(): void {
    this.#pairing = undefined;
  }
  get inviting(): number {
    return Math.max(0, (this.#pairing?.until ?? 0) - this.#now());
  }
  /** The token for the phone that knows the code. The code is used up. */
  join(code: string, name: unknown): { device: Device; token: string } | undefined {
    const p = this.#pairing;
    if (!p || p.until <= this.#now() || this.list.length >= MANY) return undefined;
    if (!timingSafeEqual(p.hash, sha(code))) {
      if (--p.tries <= 0) this.#pairing = undefined;
      return undefined;
    }
    this.#pairing = undefined;
    const token = randomBytes(32).toString("base64url");
    const device = { id: randomBytes(6).toString("hex"), name: plain(name), hash: sha(token).toString("hex") };
    this.list.push(device);
    return { device, token };
  }
  find(header: string | undefined): Device | undefined {
    const token = /^Bearer ([\w-]{43})$/.exec(header ?? "")?.[1];
    if (!token) return undefined;
    const h = sha(token);
    return this.list.filter(d => timingSafeEqual(Buffer.from(d.hash, "hex"), h))[0];
  }
  forget(id: string): boolean {
    const n = this.list.length;
    this.list = this.list.filter(d => d.id !== id);
    return this.list.length < n;
  }
}

/** Counts, for each name, what happened in the last while. */
export class Limit {
  #most: number;
  #window: number;
  #now: () => number;
  #seen = new Map<string, number[]>();
  constructor(most: number, now: () => number, window: number = WINDOW) {
    [this.#most, this.#window, this.#now] = [most, window, now];
  }
  #recent(who: string): number[] {
    const v = (this.#seen.get(who) ?? []).filter(t => this.#now() - t < this.#window);
    v.length ? this.#seen.set(who, v) : this.#seen.delete(who);
    return v;
  }
  full = (who: string): boolean => this.#recent(who).length >= this.#most;
  add(who: string): void {
    // Not more of them than there can be phones on a private network.
    if (this.#seen.size > 256) this.#seen.clear();
    this.#seen.set(who, [...this.#recent(who), this.#now()]);
  }
}
