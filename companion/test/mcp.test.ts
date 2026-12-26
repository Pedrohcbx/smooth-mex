import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import { Server } from "../src/mcp/server.ts";
import { Tools } from "../src/mcp/tools.ts";

const here = (f: string) => fileURLToPath(new URL(f, import.meta.url));
const file = (f: string) => readFileSync(here(`share/${f}`), "utf8");
const AT = 1766700030;
const start = (read: (f: string) => string | undefined = file, now = AT) => {
  const s = new Server(new Tools(read, () => now));
  const ask = (method: string, params?: object): any => JSON.parse(s.answer(JSON.stringify({ jsonrpc: "2.0", id: 1, method, params })) ?? "null");
  const call = (name: string, args?: object): any => {
    const r = ask("tools/call", { name, arguments: args });
    return r.result && !r.result.isError ? JSON.parse(r.result.content[0].text) : r;
  };
  return { s, ask, call };
};

test("clients of both kinds are greeted", () => {
  const { s, ask } = start();
  assert.equal(ask("initialize", { protocolVersion: "2025-06-18", capabilities: {} }).result.protocolVersion, "2025-06-18");
  assert.equal(ask("initialize", { protocolVersion: "1999-01-01" }).result.protocolVersion, "2025-11-25");
  assert.equal(s.answer('{"jsonrpc":"2.0","method":"notifications/initialized"}'), undefined);
  assert.deepEqual(ask("ping").result, {});
  const _meta = { "io.modelcontextprotocol/protocolVersion": "2026-07-28", "io.modelcontextprotocol/clientCapabilities": {} };
  const d = ask("server/discover", { _meta }).result;
  assert.ok(d.resultType === "complete" && d.supportedVersions.includes("2026-07-28") && d.ttlMs > 0);
  assert.equal(ask("tools/list", { _meta }).result.resultType, "complete");
  assert.equal(ask("tools/list").result.resultType, undefined);
  const wrong = ask("tools/list", { _meta: { ..._meta, "io.modelcontextprotocol/protocolVersion": "2099-01-01" } }).error;
  assert.deepEqual([wrong.code, wrong.data.supported], [-32022, ["2026-07-28"]]);
});

test("nonsense gets an error and does no harm", () => {
  const { s, ask, call } = start();
  const code = (t: string) => JSON.parse(s.answer(t) ?? "null")?.error?.code;
  assert.deepEqual([code("{"), code("[]"), code('{"id":1}'), code('{"jsonrpc":"2.0","id":1,"method":"x"}')], [-32700, -32600, -32600, -32601]);
  assert.equal(s.answer('{"jsonrpc":"2.0","id":1,"result":{}}'), undefined);
  assert.equal(ask("tools/call", {}).error.code, -32602);
  for (const [n, a] of [["kill", {}], ["computer_history", { hours: 25 }], ["computer_history", { hours: "1" }], ["top_processes", { by: "path" }], ["computer_status", { file: "C:\\" }]] as const)
    assert.equal(call(n, a).error.code, -32602, n);
});

test("every tool only reads", () => {
  for (const t of start().ask("tools/list").result.tools) assert.ok(t.annotations.readOnlyHint === true && t.inputSchema.additionalProperties === false);
});

test("the answers", () => {
  const { call } = start();
  const s = call("computer_status");
  assert.ok(s.smooth_is_running && s.processor_percent === 12.5 && s.memory.used_mb === 8192 && s.graphics_card.celsius === 61 && s.disks[0].free_gb === 100);
  assert.deepEqual(call("top_processes").programs.map((p: any) => p.name), ["opera", "Code"]);
  assert.deepEqual(call("top_processes", { by: "memory", count: 1 }).programs, [{ name: "Code", processor_percent: 2, memory_mb: 3072 }]);
  assert.deepEqual(call("recent_alerts").alerts.map((a: any) => [a.kind, a.value, a.unit]), [["gpu", 88, "°C"], ["process", 99, "% of one core"]]);
  assert.deepEqual(call("startup_programs").programs[1], { name: "OneDrive", file: "OneDrive.exe", switched_on: false });
  const h = call("computer_history", { hours: 1 });
  assert.equal(h.minutes_per_step, 5);
  assert.deepEqual(h.steps.length, 1);
  assert.deepEqual([h.steps[0].processor_percent, h.steps[0].graphics_percent, h.steps[0].disks_percent_in_use], [{ average: 15, most: 20 }, { average: 30, most: 30 }, { C: 90.5 }]);
});

test("old, missing and broken files", () => {
  assert.equal(start(file, AT + 1000).call("computer_status").smooth_is_running, false);
  for (const read of [() => undefined, () => "{", () => '{"v":2}', () => "null"]) assert.equal(start(read).call("computer_status").result.isError, true);
  const { call } = start(f => (f === "now.json" ? '{"v":1,"at":1766700000,"processes":7,"startup":[1,{"name":"a\\n\\u202eb","file":9}]}' : "x\n{}\n"));
  assert.deepEqual(call("startup_programs").programs, [{ name: "a b", file: "", switched_on: false }]);
  assert.deepEqual([call("top_processes").programs, call("computer_history").steps, call("computer_status").graphics_card], [[], [], null]);
});

test("the real process, locked in", async () => {
  const [src, share] = [here("../src/"), here("share/")];
  const p = spawn(process.execPath, ["--permission", `--allow-fs-read=${src}*`, `--allow-fs-read=${share}*`, "--no-warnings", `${src}mcp.ts`, share], { stdio: ["pipe", "pipe", "inherit"] });
  p.stdin.end('{"jsonrpc":"2.0","id":1,"method":"initialize","params":{}}\n{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"computer_status"}}\n');
  let out = "";
  for await (const b of p.stdout) out += b;
  const [a, b] = out.trim().split("\n").map(l => JSON.parse(l));
  assert.equal(a.result.serverInfo.name, "smooth");
  assert.equal(JSON.parse(b.result.content[0].text).processor_percent, 12.5);
});
