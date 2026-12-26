import assert from "node:assert/strict";
import { mkdir, mkdtemp, readdir, readFile, rm, writeFile } from "node:fs/promises";
import { spawn } from "node:child_process";
import { connect } from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { test, type TestContext } from "node:test";
import { fileURLToPath } from "node:url";
import { Refused } from "../src/integration.ts";
import { Devices, Limit } from "../src/iphone/devices.ts";
import { clean, Folder, OUT } from "../src/iphone/folder.ts";
import { boundary, files, type Taker } from "../src/iphone/form.ts";
import { address, Server, tailscale } from "../src/iphone/server.ts";

test("names are only names", () => {
  for (const [n, c] of [
    ["IMG_0001.HEIC", "IMG_0001.HEIC"],
    ["férias 🏖.mov", "férias 🏖.mov"],
    ["..\\..\\Startup\\a.lnk", "a.lnk"],
    ["/etc/../x.txt", "x.txt"],
    ["C:\\a.txt:evil", "a.txtevil"],
    ["a.txt::$DATA", "a.txt$DATA"],
    ["..", "file"],
    ["", "file"],
    ["con.txt", "_con.txt"],
    ["COM1", "_COM1"],
    ["nul.tar.gz", "_nul.tar.gz"],
    ["a. . .", "a"],
    ["foto\u202egpj.exe", "fotogpj.exe"],
    ["a\0b\n.txt", "ab.txt"],
    [".bashrc", "bashrc"],
    ["x".repeat(300) + ".jpg", "x".repeat(100) + ".jpg"],
  ] as const)
    assert.equal(clean(n), c, n);
});

test("a form, however it is cut into pieces", async () => {
  const body = Buffer.from(
    '--XX\r\nContent-Disposition: form-data; name="note"\r\n\r\nhello\r\n--XX\r\nContent-Disposition: form-data; name="file"; filename="a \\"b\\".txt"\r\nContent-Type: text/plain\r\n\r\none\r\n--X two\r\n\r\n--XX\r\nContent-Disposition: form-data; name="file"; filename*=UTF-8\'\'f%C3%A9.bin\r\n\r\n\r\n--XX--\r\n',
  );
  for (let size = 1; size <= body.length; size++) {
    const got: [string, string][] = [];
    const to: Taker = { open: async n => void got.push([n, ""]), write: async b => void (got.at(-1)![1] += b), close: async () => void (got.at(-1)![1] += "|") };
    const cut = (async function* () {
      for (let i = 0; i < body.length; i += size) yield body.subarray(i, i + size);
    })();
    assert.equal(await files(cut, "XX", to), 2);
    assert.deepEqual(got, [['a "b".txt', "one\r\n--X two\r\n|"], ["fé.bin", "|"]], `pieces of ${size}`);
  }
  const none: Taker = { open: async () => {}, write: async () => {}, close: async () => {} };
  for (const bad of ["", "--XX\r\n", "--XX", "nonsense", body.toString().slice(0, -8), "--XX\r\n" + "a".repeat(9000)])
    await assert.rejects(files((async function* () { yield Buffer.from(bad); })(), "XX", none), bad.slice(0, 20));
  assert.deepEqual([boundary('multipart/form-data; boundary="a b"'), boundary("multipart/form-data; charset=x; boundary=ab"), boundary("text/plain"), boundary(undefined)], ["a b", "ab", undefined, undefined]);
});

test("only the address of Tailscale", () => {
  assert.deepEqual(["100.64.0.1", "::ffff:100.127.1.1", "100.63.1.1", "100.128.1.1", "192.168.0.2", "127.0.0.1", "::1"].map(tailscale), [true, true, false, false, false, false, false]);
  const a = (address: string) => [{ address, family: "IPv4" }] as any;
  assert.equal(address({ "Wi-Fi": a("192.168.0.2"), Tailscale: a("100.70.1.2") }), "100.70.1.2");
  assert.equal(address({ "Ethernet": a("100.70.1.2"), Tailscale: a("169.254.1.1") }), undefined);
});

test("a code lets one phone in, and for a while only", () => {
  let now = 0;
  const d = new Devices(() => now);
  assert.equal(d.join("", "x"), undefined);
  const code = d.invite();
  const made = d.join(code, "Meu\niPhone")!;
  assert.equal(made.device.name, "Meu iPhone");
  assert.equal(d.join(code, "again"), undefined);
  assert.ok(!d.save().includes(made.token));
  const later = new Devices(() => now);
  later.load(d.save());
  assert.equal(later.find(`Bearer ${made.token}`)?.id, made.device.id);
  assert.equal(later.find(`bearer ${made.token}x`), undefined);
  assert.ok(later.forget(made.device.id) && !later.find(`Bearer ${made.token}`));
  const old = d.invite();
  now += 5 * 60_000;
  assert.equal(d.join(old, "late"), undefined);
  const guessed = d.invite();
  for (let i = 0; i < 5; i++) d.join("wrong", "");
  assert.equal(d.join(guessed, "too often"), undefined);
  for (const t of ["{", "7", '[{"id":1}]', '[{"id":"a","name":"b","hash":"short"}]']) {
    d.load(t);
    assert.deepEqual(d.list, []);
  }
  const l = new Limit(2, () => now);
  l.add("a"), l.add("a");
  assert.deepEqual([l.full("a"), l.full("b")], [true, false]);
  now += 10 * 60_000;
  assert.equal(l.full("a"), false);
});

async function running(t: TestContext, near = true) {
  const folder = await mkdtemp(join(tmpdir(), "smooth-"));
  let now = 1000;
  const devices = new Devices(() => now);
  const told: any[] = [];
  const s = new Server({
    devices,
    folder,
    now: () => now,
    near: () => near,
    ask: async (what, device, more) => {
      told.push([what, device, more]);
      if (what === "power-sleep") throw new Refused("switched-off");
      return what === "clip-get" ? "olá" : "ok";
    },
    tell: (...a) => void told.push(a),
    changed: () => {},
  });
  const url = `http://127.0.0.1:${await s.listen("127.0.0.1", 0)}`;
  t.after(async () => {
    s.close();
    await rm(folder, { recursive: true });
  });
  const pair = await fetch(url + "/pair", { method: "POST", headers: { "x-smooth-code": devices.invite() }, body: '{"name":"Pedra"}' }).then(r => (near ? r.json() : undefined), () => undefined) as { url: string; auth: string };
  const ask = async (method: string, path: string, body?: string | FormData, auth: string = pair.auth, headers = {}) => {
    const r = await fetch(url + path, { method, ...(body === undefined ? {} : { body }), headers: { authorization: auth, ...headers } });
    return { status: r.status, text: await r.text(), headers: r.headers };
  };
  return { folder, url, devices, told, pair, ask, later: (ms: number) => void (now += ms) };
}

test("a phone asks", async t => {
  const { pair, url, ask, told, folder } = await running(t);
  assert.equal(pair.url, url);
  assert.deepEqual((({ status, text }) => [status, text])(await ask("GET", "/clip")), [200, "olá"]);
  assert.equal((await ask("POST", "/clip", JSON.stringify({ text: "do telefone" }))).status, 200);
  assert.deepEqual(told.at(-1), ["clip-set", "Pedra", { text: "do telefone" }]);
  for (const level of [87, "87", "87%", "86,7"]) {
    assert.equal((await ask("POST", "/battery", JSON.stringify({ level }))).status, 200);
    assert.deepEqual(told.at(-1), ["battery", "Pedra", { level: 87 }]);
  }
  assert.equal((await ask("POST", "/music/next")).status, 200);
  assert.equal((await ask("POST", "/power/sleep")).status, 403);
  const n = told.length;
  for (const [m, p, b] of [["POST", "/power/format"], ["POST", "/run", "{}"], ["GET", "/power/lock"], ["GET", "/file/../secrets"], ["POST", "/clip", "{"], ["POST", "/battery", "{}"], ["POST", "/battery", '{"level":101}'], ["POST", "/file", "x"]] as const)
    assert.equal((await ask(m, p, b)).status, 400, `${m} ${p}`);
  assert.equal((await ask("POST", "/clip", JSON.stringify({ text: "a".repeat(70_000) }))).status, 413);
  assert.equal(told.length, n);
  assert.deepEqual(await readdir(folder), []);
});

test("files there and back", async t => {
  const { ask, folder, told } = await running(t);
  const form = (name: string, text: string) => {
    const f = new FormData();
    f.append("file", new Blob([text]), name);
    return f;
  };
  assert.equal((await ask("POST", "/file", form("foto.jpg", "one"))).text, "Arquivo enviado");
  assert.equal((await ask("POST", "/file", form("../../foto.jpg", "two"))).status, 200);
  assert.deepEqual([await readFile(join(folder, "foto.jpg"), "utf8"), await readFile(join(folder, "foto (2).jpg"), "utf8")], ["one", "two"]);
  assert.deepEqual(told.at(-1), ["file-put", "Pedra", { count: 1 }]);
  assert.equal((await ask("GET", "/file")).status, 404);
  await mkdir(join(folder, OUT));
  await writeFile(join(folder, OUT, "desktop.ini"), "no");
  await writeFile(join(folder, OUT, 'contrato "é".pdf'.replaceAll('"', "'")), "new");
  const r = await ask("GET", "/file");
  assert.equal(r.text, "new");
  assert.match(r.headers.get("content-disposition")!, /filename="contrato '_'\.pdf"; filename\*=UTF-8''contrato%20%27%C3%A9%27\.pdf/);
});

test("what breaks off is not kept, and what is too large neither", async t => {
  const { url, pair, folder } = await running(t);
  const s = connect(Number(new URL(url).port), "127.0.0.1");
  s.write(`POST /file HTTP/1.1\r\nHost: x\r\nAuthorization: ${pair.auth}\r\nContent-Type: multipart/form-data; boundary=XX\r\nContent-Length: 9999\r\n\r\n--XX\r\nContent-Disposition: form-data; name="f"; filename="half.bin"\r\n\r\n${"a".repeat(2000)}`);
  while (!(await readdir(folder)).length) await new Promise(r => setTimeout(r, 5));
  s.destroy();
  for (let i = 0; (await readdir(folder)).length; i++) {
    assert.ok(i < 200);
    await new Promise(r => setTimeout(r, 5));
  }
  const to = new Folder(folder, 3);
  await to.open("a");
  await assert.rejects(to.write(Buffer.from("four")), /too-large/);
  await to.drop();
  assert.deepEqual(await readdir(folder), []);
  await assert.rejects(to.room(10), /too-large/);
});

test("strangers", async t => {
  const { ask, told, pair, later, devices } = await running(t);
  assert.equal((await ask("GET", "/hello", undefined, pair.auth, { origin: "https://example.com" })).status, 403);
  assert.equal((await ask("GET", "/hello")).status, 200);
  for (let i = 0; i < 10; i++) assert.equal((await ask("GET", "/clip", undefined, "Bearer " + "a".repeat(43))).status, 401);
  // Now even the right one waits.
  assert.equal((await ask("GET", "/hello")).status, 429);
  assert.ok(told.every(a => a[0] !== "clip-get"));
  later(10 * 60_000);
  assert.equal((await ask("GET", "/hello")).status, 200);
  devices.forget(devices.list[0]!.id);
  assert.equal((await ask("GET", "/hello")).status, 401);
});

test("somebody from another network gets nothing at all", async t => {
  const { url } = await running(t, false);
  await assert.rejects(fetch(url + "/hello"));
});

test("the rights Smooth starts it with are enough, and no more", async t => {
  const folder = await mkdtemp(join(tmpdir(), "smooth-"));
  t.after(() => rm(folder, { recursive: true }));
  await mkdir(join(folder, OUT));
  await writeFile(join(folder, OUT, "for the phone.txt"), "x");
  const src = fileURLToPath(new URL("../src/", import.meta.url));
  const code = `
    const { Folder, newest } = await import(${JSON.stringify(new URL("../src/iphone/folder.ts", import.meta.url).href)});
    const f = new Folder(${JSON.stringify(folder)});
    await f.room(1).catch(e => { if (e.code !== "no-room") throw e; });
    await f.open("a.txt"); await f.write(Buffer.from("b")); await f.close();
    await f.open("gone.txt"); await f.drop();
    const n = await newest(${JSON.stringify(folder)});
    const { writeFile } = await import("node:fs/promises");
    const out = await writeFile(${JSON.stringify(join(folder, "..", "smooth-outside"))}, "x").then(() => "written", e => e.code);
    console.log(n.name, out);`;
  const p = spawn(process.execPath, ["--permission", "--allow-net", `--allow-fs-read=${src}*`, `--allow-fs-read=${join(folder, "*")}`, `--allow-fs-write=${join(folder, "*")}`, "--no-warnings", "--input-type=module", "-e", code], { stdio: ["ignore", "pipe", "inherit"] });
  let out = "";
  for await (const b of p.stdout) out += b;
  assert.equal(out.trim(), "for the phone.txt ERR_ACCESS_DENIED");
  assert.deepEqual((await readdir(folder)).filter(n => !n.includes(":")).sort(), [OUT, "a.txt"]);
});
