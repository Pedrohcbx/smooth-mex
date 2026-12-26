// Lets Claude look at this computer. Started by Claude, not by Smooth: it reads the few files Smooth writes for it and nothing
// else, has no network, and can change nothing. The folder with the files is the only argument.
import { readFileSync } from "node:fs";
import { join } from "node:path";
import { Server } from "./mcp/server.ts";
import { Tools } from "./mcp/tools.ts";
import { Lines } from "./protocol.ts";

const folder = process.argv[2];
if (!folder) {
  console.error("The folder with the files of Smooth is missing. Copy the setup again from Smooth's settings.");
  process.exit(2);
}
const read = (name: string): string | undefined => {
  try {
    return readFileSync(join(folder, name), "utf8");
  } catch {
    return undefined;
  }
};
const server = new Server(new Tools(read, () => Math.floor(Date.now() / 1000)));
const lines = new Lines();
for await (const part of process.stdin) {
  for (const line of lines.push(Buffer.from(part))) {
    const answer = server.answer(line);
    if (answer) process.stdout.write(answer + "\n");
  }
}
