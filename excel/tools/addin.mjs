import * as fs from "node:fs";
import { spawnSync } from "node:child_process";
import path from "node:path";
import { fileURLToPath } from "node:url";
const excel = path.resolve(path.dirname(fileURLToPath(import.meta.url)), "..");
const root = path.dirname(excel);
const read = (file) => fs.readFileSync(path.join(excel, file), "utf8");
const fail = (message) => {
  throw new Error(message);
};
const shape = (type) => {
  if (!["number", "Range", "number[][]"].includes(type.trim())) fail(`Unsupported type ${type}`);
  return { type: "number", dimensionality: type.trim() === "number" ? "scalar" : "matrix" };
};
function metadata() {
  const functions = [];
  for (const file of fs
    .readdirSync(path.join(excel, "src"))
    .filter((f) => f.endsWith(".ts"))
    .sort()) {
    const source = read(`src/${file}`);
    for (const match of source.matchAll(
      /\/\*\*([\s\S]*?)\*\/\s*export function (\w+)\(([^)]*)\):\s*([^\{]+)\{/g,
    )) {
      const doc = match[1].replace(/^\s*\* ?/gm, "").trim();
      const id = doc.match(/@customfunction\s+(\w+)/)?.[1];
      if (!id) continue;
      const description = doc.split(/\s*@/)[0].trim();
      if (!description) fail(`${id}: missing description`);
      const signature = match[3].split(",").filter((p) => p.trim());
      const parameters = signature.map((p) => {
        const [name, type] = p.trim().split(/\s*:\s*/);
        const text = doc.match(new RegExp(`@param[ \\t]+${name}([^\\n]*)`))?.[1].trim();
        if (!text) fail(`${id}: @param ${name} missing text`);
        return { name, description: text, ...shape(type) };
      });
      if (functions.some((f) => f.id === id)) fail(`${id}: duplicate id`);
      functions.push({ id, name: id, description, parameters, result: shape(match[4]) });
    }
  }
  if (!functions.length) fail("No custom functions found");
  return JSON.stringify({ functions }, null, 2) + "\n";
}
function functionsJson(check) {
  const expected = metadata();
  if (check) {
    const actual = fs.existsSync(path.join(excel, "generated/functions.json"))
      ? read("generated/functions.json")
      : "";
    const lines = expected.split("\n"),
      old = actual.split("\n");
    const index = lines.findIndex((line, i) => line !== old[i]);
    if (index !== -1 || lines.length !== old.length) {
      const i = index === -1 ? lines.length : index;
      const ids = [
        ...lines
          .slice(0, i + 1)
          .join("\n")
          .matchAll(/"id": "([^"]+)"/g),
      ];
      fail(`${ids.at(-1)?.[1] ?? "functions.json"}: differs at line ${i + 1}`);
    }
  } else {
    fs.mkdirSync(path.join(excel, "generated"), { recursive: true });
    fs.writeFileSync(path.join(excel, "generated/functions.json"), expected);
  }
}
// Parse the manifest XML subset; reject declarations, unmatched tags and malformed attributes.
function xml(text) {
  const stack = [],
    nodes = [];
  let roots = 0;
  const tokens = text.match(/<!--[\s\S]*?-->|<\?[\s\S]*?\?>|<[^>]*>|[^<]+/g) ?? [];
  if (tokens.join("") !== text) fail("Malformed XML delimiter");
  for (const token of tokens) {
    if (token.startsWith("<!--")) {
      if (token.slice(4, -3).includes("--")) fail("Malformed XML comment");
      continue;
    }
    if (token.startsWith("<?xml ") && text.startsWith(token)) continue;
    if (!token.startsWith("<")) {
      if (
        (!stack.length && token.trim()) ||
        /&(?!amp;|lt;|gt;|quot;|apos;|#\d+;|#x[\da-fA-F]+;)/.test(token)
      )
        fail("Malformed XML text");
      if (stack.length) stack.at(-1).text += token;
      continue;
    }
    const close = token.match(/^<\/([A-Za-z_][\w:.-]*)\s*>$/);
    if (close) {
      if (stack.pop()?.tag !== close[1]) fail("Malformed XML closing tag");
      continue;
    }
    const open = token.match(
      /^<([A-Za-z_][\w:.-]*)((?:\s+[A-Za-z_][\w:.-]*\s*=\s*"(?:[^"<&]|&(?:amp|lt|gt|quot|apos|#\d+|#x[\da-fA-F]+);)*")*)\s*(\/?)>$/,
    );
    if (!open) fail("Malformed XML tag");
    const attrs = Object.fromEntries(
      [...open[2].matchAll(/([\w:.-]+)\s*=\s*"([^"]*)"/g)].map((m) => [m[1], m[2]]),
    );
    if (Object.keys(attrs).length !== [...open[2].matchAll(/=/g)].length)
      fail("Duplicate XML attribute");
    const node = { tag: open[1], attrs, text: "" };
    if (!stack.length) roots++;
    nodes.push(node);
    if (!open[3]) stack.push(node);
  }
  if (stack.length || roots !== 1) fail("Malformed XML document");
  return nodes;
}
const resources = [
  "excel/src/register.js",
  "excel/src/functions.html",
  "excel/generated/functions.json",
];
function checkManifest(out) {
  const nodes = xml(read("manifest.xml"));
  const value = (tag) => nodes.find((n) => n.tag === tag)?.text.trim();
  if (!/^[\da-f]{8}-(?:[\da-f]{4}-){3}[\da-f]{12}$/i.test(value("Id") ?? ""))
    fail("Manifest Id must be a GUID");
  if (value("Version") !== JSON.parse(read("package.json")).version + ".0")
    fail("Manifest Version mismatch");
  const namespace = nodes.find((n) => n.tag === "Namespace")?.attrs.resid;
  if (
    !namespace ||
    !nodes.some((n) => n.attrs.id === namespace && n.attrs.DefaultValue === "CUBICEOS")
  )
    fail("Manifest namespace must be CUBICEOS");
  for (const n of nodes) {
    const url = n.attrs.DefaultValue ?? n.attrs.Default;
    if (n.tag !== "bt:Url" && n.tag !== "SourceLocation") continue;
    if (!url && n.attrs.resid) continue;
    if (!url) fail("Missing resource URL");
    const parsed = new URL(url),
      file = parsed.pathname.slice(1);
    if (parsed.origin !== "https://localhost:3000" || !resources.includes(file))
      fail(`Missing manifest resource: ${url}`);
    const source = file.endsWith("register.js") ? file.replace(/\.js$/, ".ts") : file;
    if (!fs.existsSync(path.join(out ?? root, out ? file : source)))
      fail(`Missing manifest file: ${file}`);
  }
  const ids = new Set(nodes.filter((n) => n.attrs.id).map((n) => n.attrs.id));
  for (const n of nodes)
    if (n.attrs.resid && !ids.has(n.attrs.resid)) fail(`Missing resource id: ${n.attrs.resid}`);
}
function build(output) {
  if (!output) fail("build requires an output directory");
  checkManifest();
  const out = path.resolve(output);
  const result = spawnSync(
    "tsc",
    ["-p", path.join(excel, "tsconfig.json"), "--rootDir", root, "--outDir", out],
    { stdio: "inherit" },
  );
  if (result.error || result.status !== 0) fail("TypeScript build failed");
  const files = [
    "wasm/js/cubic-eos.js",
    ...resources.filter((f) => !f.endsWith("register.js")),
    "excel/manifest.xml",
  ];
  for (const file of files) {
    fs.mkdirSync(path.dirname(path.join(out, file)), { recursive: true });
    fs.copyFileSync(path.join(root, file), path.join(out, file));
  }
  const module = path.join(root, "target/wasm/ricemath_cubic_eos_wasm.wasm");
  if (fs.existsSync(module))
    fs.copyFileSync(module, path.join(out, "excel/src/ricemath_cubic_eos_wasm.wasm"));
  else console.log("SKIPPED: wasm module is not built; add-in wasm copy");
  fs.writeFileSync(path.join(out, "package.json"), JSON.stringify({ type: "module" }) + "\n");
  checkManifest(out);
}
try {
  const [command, arg] = process.argv.slice(2);
  if (command === "functions-json") functionsJson(arg === "--check");
  else if (command === "check-manifest") checkManifest();
  else if (command === "build") build(arg);
  else fail("Usage: addin.mjs functions-json [--check] | check-manifest | build <out>");
} catch (error) {
  console.error(error.message);
  process.exitCode = 1;
}
