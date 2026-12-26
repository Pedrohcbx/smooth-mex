import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { format, Lines, MAX, parse } from "../src/protocol.ts";

const examples = JSON.parse(readFileSync(new URL("messages.json", import.meta.url), "utf8"));

test("the examples of what Smooth says", () => {
  for (const m of examples.to_node.good) {
    const { v: _, ...rest } = m;
    assert.deepEqual(parse(JSON.stringify(m)), rest);
  }
  for (const m of examples.to_node.bad) assert.equal(parse(JSON.stringify(m)), undefined, JSON.stringify(m));
  for (const t of ["", "{", "null", '{"v":1,"type":"bye"']) assert.equal(parse(t), undefined);
  assert.equal(parse(JSON.stringify({ v: 1, type: "secret", id: 1, value: "ł".repeat(5000) })), undefined);
});

test("what we say looks like the examples", () => {
  for (const m of examples.from_node.good) {
    const { v: _, ...rest } = m;
    const line = format(rest);
    assert.ok(line.endsWith("\n") && !line.slice(0, -1).includes("\n"));
    assert.deepEqual(JSON.parse(line), m);
  }
});

test("lines arrive in pieces, also in the middle of a letter", () => {
  const l = new Lines();
  const b = Buffer.from('{"a":"łódź"}\nsecond\nthi');
  const out: string[] = [];
  for (const x of b) out.push(...l.push(Buffer.from([x])));
  assert.deepEqual(out, ['{"a":"łódź"}', "second"]);
  assert.deepEqual(l.push(Buffer.from("rd\n\n")), ["third", ""]);
});

test("a line that is too long ends it", () => {
  assert.equal(new Lines().push(Buffer.from("x".repeat(MAX) + "\n")).length, 1);
  assert.throws(() => new Lines().push(Buffer.alloc(MAX + 1, 120)));
  assert.throws(() => new Lines().push(Buffer.from("x".repeat(MAX + 1) + "\n")));
});
