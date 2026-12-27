import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { spawnSync } from "node:child_process";
import { test } from "node:test";

const marker = "<!-- expected output of excel/examples/example.ts -->";
const doc = readFileSync("docs/excel.md", "utf8");

function block(text: string, language: string): string {
  const tail = text.split(marker)[1];
  assert.ok(tail, "missing example marker");
  const value = tail.split("```" + language + "\n")[1]?.split("```")[0];
  assert.ok(value, `missing ${language} block after example marker`);
  return value;
}

function compareOutput(text: string, actual: string): void {
  const expected = block(text, "text").split("\n");
  const lines = actual.split("\n");
  for (let i = 0; i < Math.max(expected.length, lines.length); i++) {
    assert.equal(lines[i], expected[i], `example output line ${String(i + 1)}`);
  }
}

await test("Given the guide, when the Node example runs, then output and source match", async (): Promise<void> => {
  const wasm = process.env.RICEMATH_CUBIC_EOS_WASM;
  assert.ok(wasm, "RICEMATH_CUBIC_EOS_WASM must name the wasm module");
  const { example } = await import("../examples/example.ts");
  const result = spawnSync(
    process.execPath,
    ["--experimental-strip-types", "excel/examples/example.ts", wasm],
    { encoding: "utf8", timeout: 10000 },
  );
  assert.equal(result.status, 0, result.stderr);
  compareOutput(doc, result.stdout);
  assert.equal(result.stdout, await example(wasm));
});

await test("Given a changed output line, when compared, then failure names that line", (): void => {
  const output = block(doc, "text");
  const lines = output.split("\n");
  for (let i = 0; i < lines.length - 1; i++) {
    const changed = [...lines];
    changed[i] = `${changed[i] ?? ""} changed`;
    assert.throws(
      (): void => {
        compareOutput(doc.replace(output, changed.join("\n")), output);
      },
      new RegExp(`example output line ${String(i + 1)}\\b`),
    );
  }
  assert.throws((): void => {
    compareOutput(doc, output + "extra\n");
  }, /example output line/);
});

await test("Given the guide, when inspected, then sections, install steps and every id exist", (): void => {
  for (const section of [
    "Install",
    "Quick start",
    "Functions",
    "Errors",
    "Number types",
    "Accuracy",
    "Release notes",
    "Help",
    "Technical notes",
  ])
    assert.ok(doc.includes(`## ${section}\n`), section);
  assert.ok(!doc.includes("TO" + "DO"));
  const metadata = JSON.parse(readFileSync("excel/generated/functions.json", "utf8")) as {
    functions: { id: string }[];
  };
  // Functions marked "XLL only" are in the XLL add-in, not in the Office add-in metadata.
  const documented = [...doc.matchAll(/^### `CUBICEOS\.(\w+)`\n((?:(?!### ).*\n?)*)/gm)]
    .filter((match): boolean => !(match[2] ?? "").includes(" XLL only."))
    .map((match): string => match[1] ?? "");
  const ids = metadata.functions.map((fn): string => fn.id);
  assert.deepEqual(documented.sort(), ids.filter((id): boolean => !id.endsWith("_U")).sort());
  // The _U functions are described in the Uncertainty section, not as plain functions.
  const section = doc.split("\n## Uncertainty\n")[1];
  assert.ok(section, "missing Uncertainty section");
  for (const id of ids.filter((name): boolean => name.endsWith("_U")))
    assert.ok(section.includes(`CUBICEOS.${id}`), id);
});

await test("Given each function example, when replayed, then its formula and value are in the example output", async (): Promise<void> => {
  const wasm = process.env.RICEMATH_CUBIC_EOS_WASM;
  assert.ok(wasm, "RICEMATH_CUBIC_EOS_WASM must name the wasm module");
  const { example } = await import("../examples/example.ts");
  const replayed = (await example(wasm)).split("\n");
  const shown = [...doc.matchAll(/^ {2}(=CUBICEOS\.[^|\n]+ \| [^\n]+)$/gm)].map(
    (m): string => m[1] ?? "",
  );
  assert.ok(shown.length >= 5, "function examples are present");
  for (const line of shown) assert.ok(replayed.includes(line), `example not replayed: ${line}`);
});
