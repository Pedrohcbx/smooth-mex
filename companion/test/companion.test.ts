import assert from "node:assert/strict";
import { test } from "node:test";
import { setImmediate as soon } from "node:timers/promises";
import { Companion } from "../src/companion.ts";
import { type Integration, type Smooth } from "../src/integration.ts";
import { Test } from "../src/integrations/test.ts";
import type { ToSmooth } from "../src/protocol.ts";

function start(make: { [n: string]: () => Integration }) {
  const said: ToSmooth[] = [];
  const c = new Companion(make, m => said.push(m));
  const now = async () => (await soon(), said.splice(0));
  return { c, now };
}

test("an integration is switched on, asked and switched off", async () => {
  const { c, now } = start({ test: () => new Test() });
  c.take({ type: "welcome", on: ["test"] });
  c.take({ type: "enable", name: "test" });
  assert.deepEqual(await now(), [{ type: "state", name: "test", state: "ready" }]);
  c.take({ type: "action", id: 1, name: "test", action: "time", args: {} });
  const [data, result] = await now();
  assert.ok(data?.type === "data" && /^\d\d:\d\d:\d\d$/.test(String(data.data["time"])));
  assert.deepEqual(result, { type: "result", id: 1, ok: true });
  c.take({ type: "action", id: 2, name: "test", action: "format-disk", args: {} });
  assert.deepEqual(await now(), [{ type: "result", id: 2, ok: false, code: "unknown-action" }]);
  c.take({ type: "disable", name: "test" });
  c.take({ type: "action", id: 3, name: "test", action: "time", args: {} });
  assert.deepEqual(await now(), [
    { type: "state", name: "test", state: "off" },
    { type: "result", id: 3, ok: false, code: "switched-off" },
  ]);
  c.take({ type: "enable", name: "other" });
  c.take({ type: "ping", id: 9 });
  assert.deepEqual(await now(), [
    { type: "state", name: "other", state: "error", code: "unknown-integration" },
    { type: "pong", id: 9 },
  ]);
});

test("one that fails says nothing about why, and nothing after it is off", async () => {
  let kept: Smooth | undefined;
  const { c, now } = start({
    bad: () => ({ start: () => Promise.reject(new Error("token=abc")), act: () => {} }),
    late: () => ({ start: s => void (kept = s), act: () => {} }),
  });
  c.take({ type: "welcome", on: ["bad", "late"] });
  assert.deepEqual(await now(), [{ type: "state", name: "bad", state: "error", code: "failed" }]);
  c.stop();
  await now();
  kept?.data({ a: 1 });
  assert.deepEqual(await now(), []);
});

test("secrets are asked for", async () => {
  let got: string | null | undefined;
  const { c, now } = start({ x: () => ({ start: async s => void (got = await s.secret.get("token")), act: () => {} }) });
  c.take({ type: "welcome", on: ["x"] });
  assert.deepEqual(await now(), [{ type: "secret-get", id: 1, name: "x", key: "token" }]);
  c.take({ type: "secret", id: 5, value: "not asked for" });
  c.take({ type: "secret", id: 1, value: "s" });
  await now();
  assert.equal(got, "s");
});
