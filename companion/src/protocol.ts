// The messages between Smooth and this process, one JSON object per line. The other side is `crates/core/src/companion.rs`;
// the examples in `test/messages.json` are tried on both. What is not exactly as described here is dropped.

export const VERSION = 1;
/** The longest line, in bytes. */
export const MAX = 64 * 1024;

export type State = "off" | "connecting" | "ready" | "needs-login" | "error";
export type Json = null | boolean | number | string | Json[] | { [k: string]: Json };
export type Args = { [k: string]: Json };

export type FromSmooth =
  | { type: "welcome"; on: string[] }
  | { type: "enable"; name: string }
  | { type: "disable"; name: string }
  | { type: "action"; id: number; name: string; action: string; args: Args }
  | { type: "secret"; id: number; value: string | null }
  | { type: "ping"; id: number }
  | { type: "bye" };

export type ToSmooth =
  | { type: "hello"; key: string }
  | { type: "state"; name: string; state: State; code?: string }
  | { type: "data"; name: string; data: Args }
  | { type: "result"; id: number; ok: boolean; code?: string }
  | { type: "secret-get"; id: number; name: string; key: string }
  | { type: "secret-set"; name: string; key: string; value: string }
  | { type: "secret-delete"; name: string; key: string }
  | { type: "pong"; id: number };

type Check = (v: unknown) => boolean;
export const isObject = (v: unknown): v is { [k: string]: unknown } => typeof v === "object" && v !== null && !Array.isArray(v);
/** Names of integrations and actions, codes of errors, keys of secrets. */
const word: Check = v => typeof v === "string" && /^[a-z0-9-]{1,32}$/.test(v);
const id: Check = v => Number.isInteger(v) && (v as number) >= 1 && (v as number) <= 0xffffffff;
const words: Check = v => Array.isArray(v) && v.length <= 32 && v.every(word);
const secret: Check = v => v === null || (typeof v === "string" && Buffer.byteLength(v) <= 8192);

const SHAPES: { [type: string]: { [field: string]: Check } } = {
  welcome: { on: words },
  enable: { name: word },
  disable: { name: word },
  action: { id, name: word, action: word, args: isObject },
  secret: { id, value: secret },
  ping: { id },
  bye: {},
};

/** The message in a line, or nothing if there is anything wrong with it. */
export function parse(line: string): FromSmooth | undefined {
  let m: unknown;
  try {
    m = JSON.parse(line);
  } catch {
    return undefined;
  }
  if (!isObject(m) || m["v"] !== VERSION || typeof m["type"] !== "string" || !Object.hasOwn(SHAPES, m["type"])) return undefined;
  const { v: _, type, ...rest } = m;
  const shape = SHAPES[type as string]!;
  const fields = Object.keys(shape);
  if (Object.keys(rest).length !== fields.length) return undefined;
  if (!fields.every(f => Object.hasOwn(rest, f) && shape[f]!(rest[f]))) return undefined;
  return { type, ...rest } as FromSmooth;
}

export const format = (m: ToSmooth): string => JSON.stringify({ v: VERSION, ...m }) + "\n";

/** Cuts what arrives into lines. */
export class Lines {
  #rest: Buffer = Buffer.alloc(0);
  /** The lines that are complete now. Throws when one is too long: nobody honest sends that. */
  push(b: Buffer): string[] {
    const all = Buffer.concat([this.#rest, b]);
    const out: string[] = [];
    let from = 0;
    for (let at = all.indexOf(10); at >= 0; at = all.indexOf(10, from)) {
      if (at - from > MAX) throw new Error("line-too-long");
      out.push(all.toString("utf8", from, at));
      from = at + 1;
    }
    this.#rest = all.subarray(from);
    if (this.#rest.length > MAX) throw new Error("line-too-long");
    return out;
  }
}
