// Files out of a form (multipart/form-data), as they arrive: a video does not fit into memory. Only what Shortcuts sends is
// understood, and the first thing that looks different ends it.

const HEAD = 8 * 1024;
const NONE = Buffer.alloc(0);

export interface Taker {
  /** A file begins. */
  open(name: string): Promise<void>;
  write(b: Buffer): Promise<void>;
  /** It is complete. */
  close(): Promise<void>;
}

/** The word between the parts, from the `Content-Type` of the request. */
export function boundary(type: string | undefined): string | undefined {
  const m = /^multipart\/form-data\s*;.*?\bboundary=(?:"([^"\r\n]{1,70})"|([^\s;"]{1,70}))/i.exec(type ?? "");
  return m?.[1] ?? m?.[2];
}

/** The name of the file in the header of a part, or nothing if it is not a file. */
function fileName(head: string): string | undefined {
  const line = head.split("\r\n").find(l => /^content-disposition\s*:/i.test(l));
  if (!line) return undefined;
  const long = /;\s*filename\*=utf-8''([^;\s]+)/i.exec(line)?.[1];
  if (long) {
    try {
      return decodeURIComponent(long);
    } catch {
      return "";
    }
  }
  const m = /;\s*filename="((?:[^"\\]|\\.)*)"/i.exec(line);
  return m?.[1]?.replace(/\\(["\\])/g, "$1").replace(/%22/g, '"');
}

/** How many files there were. Throws when the form is not whole. */
export async function files(body: AsyncIterable<Buffer>, word: string, to: Taker): Promise<number> {
  const mark = Buffer.from(`\r\n--${word}`);
  // The first mark has no line before it.
  let rest: Buffer = Buffer.from("\r\n");
  let at: "before" | "mark" | "head" | "file" | "other" | "end" = "before";
  let count = 0;
  for await (const b of body) {
    if (at === "end") continue;
    rest = rest.length ? Buffer.concat([rest, b]) : b;
    for (let more = true; more; ) {
      more = false;
      if (at === "mark") {
        if (rest.length < 2) break;
        const two = rest.toString("latin1", 0, 2);
        if (two === "--") {
          at = "end";
          rest = NONE;
          break;
        }
        if (two !== "\r\n") throw new Error("form");
        // Kept, so that a head without any lines ends like the others.
        at = "head";
      }
      if (at === "head") {
        const end = rest.indexOf("\r\n\r\n");
        if (end > HEAD || (end < 0 && rest.length > HEAD)) throw new Error("form");
        if (end < 0) break;
        const name = fileName(rest.toString("utf8", 0, end));
        rest = rest.subarray(end + 4);
        at = name === undefined ? "other" : "file";
        if (name !== undefined) {
          await to.open(name);
          count++;
        }
      }
      const end = rest.indexOf(mark);
      // The end may hold the beginning of a mark.
      const sure = end >= 0 ? end : Math.max(0, rest.length - mark.length);
      if (at === "file" && sure > 0) await to.write(rest.subarray(0, sure));
      if (end >= 0) {
        if (at === "file") await to.close();
        rest = rest.subarray(end + mark.length);
        at = "mark";
        more = true;
      } else {
        rest = rest.subarray(sure);
      }
    }
  }
  if (at !== "end") throw new Error("form");
  return count;
}
