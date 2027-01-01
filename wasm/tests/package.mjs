// Given wasm/build-npm.sh and the package of wasm/js/, when the package is packed with npm pack and the
// tarball is installed offline into a temporary folder, then the tarball lists exactly the "files" of
// package.json (and package.json), load() with no argument loads the packaged module, load(bytes) still
// works, and both give the recorded fixture result bit for bit.
// Usage: node --test wasm/tests/package.mjs [fixture_results.tsv]
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { existsSync, mkdirSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, test } from "node:test";
import { fileURLToPath, pathToFileURL } from "node:url";

const root = fileURLToPath(new URL("../..", import.meta.url));
const js = join(root, "wasm/js");
const run = (cmd, args, cwd = root) => execFileSync(cmd, args, { cwd, encoding: "utf8", maxBuffer: 1 << 30, stdio: ["ignore", "pipe", "inherit"] });
const work = mkdtempSync(join(tmpdir(), "cubic-eos-npm-"));
let packed, pkg, api;

before(() => {
  run("bash", [join(root, "wasm/build-npm.sh")]);
  pkg = JSON.parse(readFileSync(join(js, "package.json"), "utf8"));
  packed = JSON.parse(run("npm", ["pack", "--json", "--pack-destination", work, "--cache", join(work, "cache")], js))[0];
  const app = join(work, "app");
  writeFileSync(join(work, "package.json"), "{}");
  run("npm", ["install", "--offline", "--no-audit", "--no-fund", "--no-package-lock", "--prefix", app,
    "--cache", join(work, "cache"), join(work, packed.filename)], work);
  writeFileSync(join(app, "probe.mjs"), 'export * from "@ricemath/cubic-eos";\n');
});
after(() => rmSync(work, { recursive: true, force: true }));

const fixtureRow = () => {
  const path = process.argv[2] ?? join(root, "target/wasm/fixture_results.tsv");
  const text = existsSync(path) ? readFileSync(path, "utf8")
    : run("cargo", ["run", "--locked", "--quiet", "-p", "ricemath-cubic-eos-wasm", "--example", "fixture_results"]);
  const row = text.split("\n").map(line => line.split("\t"))
    .find(f => f[0] === "R" && f[1] === "f64" && f[6] === "0" && f[5] !== "-");
  assert.ok(row, "an f64 fixture row with a result");
  return row;
};
const bits = s => s.split(",").map(h => { const d = new DataView(new ArrayBuffer(8)); d.setBigUint64(0, BigInt(`0x${h}`)); return d.getFloat64(0); });

test("build-npm.sh copies the module and the licence files into wasm/js/, and git ignores them", () => {
  for (const file of ["cubic-eos.wasm", "LICENSE-MIT", "LICENSE-APACHE", "NOTICE"]) {
    assert.ok(existsSync(join(js, file)), file);
    run("git", ["check-ignore", "-q", `wasm/js/${file}`]);
  }
  for (const file of ["LICENSE-MIT", "LICENSE-APACHE", "NOTICE"])
    assert.equal(readFileSync(join(js, file), "utf8"), readFileSync(join(root, file), "utf8"), file);
  assert.ok(WebAssembly.validate(readFileSync(join(js, "cubic-eos.wasm"))));
});

test("package.json is publishable and its version equals the root Cargo.toml version", () => {
  assert.equal(pkg.private, undefined);
  assert.equal(pkg.name, "@ricemath/cubic-eos");
  const version = readFileSync(join(root, "Cargo.toml"), "utf8").match(/^version = "([^"]+)"/m)?.[1];
  assert.equal(pkg.version, version);
  assert.deepEqual([...pkg.files].sort(), ["LICENSE-APACHE", "LICENSE-MIT", "NOTICE", "README.md",
    "cubic-eos.d.ts", "cubic-eos.js", "cubic-eos.wasm", "number-forms.js", "number-exact.js", "number-runtime.js", "number-forms.d.ts", "number-form-exceptions.md"].sort());
  assert.deepEqual(pkg.publishConfig, { access: "public" });
});

// Given the root Cargo.toml and wasm/js/package.json, when the npm metadata is compared with the Cargo metadata,
// then the repository, homepage, bugs and version fields name the same GitHub repository and version.
test("package.json repository, homepage, bugs and version name the repository of the root Cargo.toml", () => {
  const cargo = readFileSync(join(root, "Cargo.toml"), "utf8");
  const repository = cargo.match(/^repository = "([^"]+)"/m)?.[1];
  assert.ok(repository, "root Cargo.toml repository");
  const version = cargo.match(/^version = "([^"]+)"/m)?.[1];
  assert.equal(pkg.repository?.url, `git+${repository}.git`, "package.json field repository.url");
  assert.equal(pkg.repository?.directory, "wasm/js", "package.json field repository.directory");
  assert.ok(pkg.homepage?.startsWith(repository), "package.json field homepage");
  assert.ok(pkg.bugs?.url?.startsWith(repository), "package.json field bugs.url");
  assert.equal(pkg.version, version, "package.json field version");
});

// Given the packed tarball, when its files are extracted and read, then no file names the old repository.
test("no file of the packed tarball names ricemath-cubic-eos-rust", () => {
  const dir = join(work, "unpacked");
  mkdirSync(dir);
  run("tar", ["-xzf", join(work, packed.filename), "-C", dir]);
  for (const file of packed.files) {
    const text = readFileSync(join(dir, "package", file.path), "latin1");
    assert.ok(!text.includes("ricemath-cubic-eos-rust"), `tarball file ${file.path} names ricemath-cubic-eos-rust`);
  }
});

test("the tarball lists the .wasm file and no file outside the files list", () => {
  const listed = packed.files.map(f => f.path).sort();
  assert.ok(listed.includes("cubic-eos.wasm"));
  assert.deepEqual(listed, [...pkg.files, "package.json"].sort());
});

test("load() with no argument and load(bytes) from the installed tarball give the fixture result", async () => {
  api = await import(pathToFileURL(join(work, "app/probe.mjs")).href);
  const [, , number, label, args, want] = fixtureRow();
  const fromPackage = await api.load();
  const fromBytes = await api.load(readFileSync(join(work, "app/node_modules/@ricemath/cubic-eos/cubic-eos.wasm")));
  assert.equal(fromPackage.version, fromBytes.version);
  for (const m of [fromPackage, fromBytes]) {
    const name = m.functionNames[Number(number)];
    assert.deepEqual(m.f64.call(name, args === "-" ? [] : bits(args)), bits(want), label);
  }
});
