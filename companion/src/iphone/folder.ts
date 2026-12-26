// The one folder this process may write to. What arrives is only put there: never opened, never in the place of something else.
import { type FileHandle, open, readdir, stat, statfs, unlink, writeFile } from "node:fs/promises";
import { join } from "node:path";
import { Refused } from "../integration.ts";
import type { Taker } from "./form.ts";

/** The largest file, in bytes. */
export const LARGEST = 4 * 2 ** 30;
/** What has to stay free on the disk. */
const SPARE = 5 * 2 ** 30;
/** What the user puts here is for the phone. */
export const OUT = "To iPhone";

/** A name Windows can keep, and nothing but a name. */
export function clean(name: string): string {
  let n = (name.normalize("NFC").split(/[\\/]/).at(-1) ?? "")
    .replace(/[\p{C}\p{Zl}\p{Zp}<>:"|?*]/gu, "")
    .trim();
  // Windows drops these at the end, and hides a name that begins with a dot from nobody but us.
  n = n.replace(/^[.\s]+|[.\s]+$/g, "");
  const dot = n.lastIndexOf(".");
  let [stem, ending] = dot > 0 ? [n.slice(0, dot), n.slice(dot)] : [n, ""];
  if (ending.length > 16) [stem, ending] = [n, ""];
  stem = [...stem].slice(0, 100).join("").replace(/[.\s]+$/, "") || "file";
  // Names of devices, whatever comes after the first dot.
  if (/^(con|prn|aux|nul|conin\$|conout\$|(com|lpt)[0-9¹²³])$/i.test((stem.split(".")[0] ?? "").trim())) stem = "_" + stem;
  return stem + ending;
}

export class Folder implements Taker {
  #at: string;
  #file: { h: FileHandle; path: string; size: number } | undefined;
  #left: number;
  constructor(at: string, largest: number = LARGEST) {
    this.#at = at;
    this.#left = largest;
  }

  async room(bytes: number): Promise<void> {
    if (bytes > this.#left) throw new Refused("too-large");
    const s = await statfs(this.#at);
    if (s.bavail * s.bsize < bytes + SPARE) throw new Refused("no-room");
  }
  async open(name: string): Promise<void> {
    const good = clean(name);
    const dot = good.lastIndexOf(".");
    const [stem, ending] = dot > 0 ? [good.slice(0, dot), good.slice(dot)] : [good, ""];
    for (let i = 1; i <= 500; i++) {
      const path = join(this.#at, i === 1 ? good : `${stem} (${i})${ending}`);
      try {
        // `x`: only if there is nothing with this name.
        this.#file = { h: await open(path, "wx"), path, size: 0 };
        return;
      } catch (e) {
        if ((e as NodeJS.ErrnoException).code !== "EEXIST") throw e;
      }
    }
    throw new Refused("no-room");
  }
  async write(b: Buffer): Promise<void> {
    const f = this.#file;
    if (!f) return;
    this.#left -= b.length;
    if (this.#left < 0) throw new Refused("too-large");
    for (let from = 0; from < b.length; ) from += (await f.h.write(b, from)).bytesWritten;
  }
  async close(): Promise<void> {
    const f = this.#file;
    if (!f) return;
    this.#file = undefined;
    await f.h.close();
    // As after a download: Windows asks before it runs something that came from elsewhere.
    if (process.platform === "win32") await writeFile(`${f.path}:Zone.Identifier`, "[ZoneTransfer]\r\nZoneId=3\r\n").catch(() => {});
  }
  /** What did not arrive whole goes again. */
  async drop(): Promise<void> {
    const f = this.#file;
    if (!f) return;
    this.#file = undefined;
    await f.h.close().catch(() => {});
    await unlink(f.path).catch(() => {});
  }
}

/** The newest file among those for the phone. */
export async function newest(at: string): Promise<{ name: string; path: string; size: number } | undefined> {
  const dir = join(at, OUT);
  let best: { name: string; path: string; size: number; time: number } | undefined;
  for (const e of await readdir(dir, { withFileTypes: true }).catch(() => [])) {
    // Nothing that points elsewhere, and not what Windows keeps in folders.
    if (!e.isFile() || /^(desktop\.ini|thumbs\.db|~\$.*)$/i.test(e.name)) continue;
    const path = join(dir, e.name);
    const s = await stat(path).catch(() => undefined);
    // Copying keeps the time of the contents, so the time it came here counts as well.
    const time = s ? Math.max(s.mtimeMs, s.ctimeMs, s.birthtimeMs) : 0;
    if (s && (!best || time > best.time)) best = { name: e.name, path, size: s.size, time };
  }
  return best;
}
