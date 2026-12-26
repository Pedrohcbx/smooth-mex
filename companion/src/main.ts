// Started by Smooth, which writes the name of a pipe and a key into our standard input.
import net from "node:net";
import { Companion } from "./companion.ts";
import { IPhone } from "./integrations/iphone.ts";
import { Test } from "./integrations/test.ts";
import { format, isObject, Lines, parse } from "./protocol.ts";

process.stdin.setEncoding("utf8");
let first = "";
for await (const part of process.stdin) {
  first += part;
  if (first.includes("\n") || first.length > 1000) break;
}
const start: unknown = JSON.parse(first);
if (!isObject(start) || typeof start["pipe"] !== "string" || typeof start["key"] !== "string") process.exit(2);
const folder = typeof start["folder"] === "string" ? start["folder"] : "";
const all = {
  test: () => new Test(),
  iphone: () => new IPhone(folder),
};

const pipe = net.connect(start["pipe"]);
const companion = new Companion(all, m => pipe.write(format(m)));
const lines = new Lines();
pipe.write(format({ type: "hello", key: start["key"] }));
pipe.on("data", (b: Buffer | string) => {
  for (const line of lines.push(Buffer.from(b))) {
    const m = parse(line);
    if (!m) continue;
    companion.take(m);
    if (m.type === "bye") {
      // On Windows the end of a pipe waits until everything was read, and nobody may be reading.
      pipe.end(() => process.exit(0));
      setTimeout(() => process.exit(0), 500);
    }
  }
});
pipe.on("error", () => process.exit(1));
// Without Smooth there is nothing to do here.
pipe.on("close", () => process.exit(0));
