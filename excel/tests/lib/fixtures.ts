import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";

const bytes = new DataView(new ArrayBuffer(8));
export function unpack(text: string): number[] {
  return text === "-"
    ? []
    : text.split(",").map((hex): number => {
        assert.match(hex, /^[0-9a-f]{16}$/);
        bytes.setBigUint64(0, BigInt(`0x${hex}`));
        return bytes.getFloat64(0);
      });
}
export function pack(values: number[]): string {
  return values.length
    ? values
        .map((value): string => {
          bytes.setFloat64(0, value);
          return bytes.getBigUint64(0).toString(16).padStart(16, "0");
        })
        .join(",")
    : "-";
}
export async function fixture(name: string): Promise<string[][]> {
  assert.match(name, /^(?:cases|values(?:_f32)?|[a-z_]+)$/);
  const folder = /^(cases|values|values_f32)$/.test(name) ? "fixtures" : "data";
  return (await readFile(new URL(`../../../tests/${folder}/${name}.tsv`, import.meta.url), "utf8"))
    .trimEnd()
    .split("\n")
    .map((line): string[] => line.split("\t"));
}
export async function results(): Promise<string[][]> {
  const file = process.env.RICEMATH_CUBIC_EOS_RESULTS;
  assert.ok(file, "RICEMATH_CUBIC_EOS_RESULTS must name the native results file");
  const lines = (await readFile(file, "utf8")).trimEnd().split("\n");
  assert.equal(lines.pop(), `END ${lines.length}`);
  const rows = lines.map((line): string[] => line.split("\t"));
  for (const row of rows) {
    assert.equal(row.length, 8);
    assert.equal(row[0], "R");
    assert.ok(row[1] === "f64" || row[1] === "f32");
  }
  return rows.filter((row): boolean => row[1] === "f64");
}
