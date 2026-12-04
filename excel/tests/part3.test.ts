import assert from "node:assert/strict";
import { readFile } from "node:fs/promises";
import { test } from "node:test";
import { load } from "../../wasm/js/cubic-eos.js";
import { setEngine } from "../src/engine.ts";
import * as functions from "../src/functions.ts";
import { pack } from "./lib/fixtures.ts";

type Binding = (...args: (number | number[][])[]) => number | number[][];
const bindings = functions as unknown as Record<string, Binding>;
await test("Given part 3, when exports are inspected, then all 16 bindings exist", (): void => {
  for (const name of "wilson_pressure wilson_bubble_pressure wilson_dew_pressure wilson_bubble_temperature wilson_dew_temperature wilson_vapor_fraction wilson_flash ln_phi tangent_plane_distance stability_test saturation_pressure saturation_z saturation_temperature bubble_pressure dew_pressure pt_flash".split(
    " ",
  )) {
    assert.equal(typeof bindings[name], "function", name);
  }
});
const wasm = process.env.RICEMATH_CUBIC_EOS_WASM;
assert.ok(wasm);
const wrapper = await load(await readFile(wasm));
setEngine(wrapper);
const f = wrapper.f64;
const c = { tc: 190.564, pc: 4.5992e6, omega: 0.01142 };
const d = { tc: 425.125, pc: 3.796e6, omega: 0.201 };
const comp = [[c.tc, c.pc, c.omega]];
const comps = [...comp, [d.tc, d.pc, d.omega]];
const mix = comps.map((row): number[] => [2, ...row]);
const m = { family: 2, comps: [c, d] };
await test("Given two valid inputs per binding, when called, then wrapper bits and spill shapes match", (): void => {
  for (const column of [false, true]) {
    const t = column ? 150 : 140;
    const x = column ? [0.3, 0.7] : [0.4, 0.6];
    const range = (a: number[]): number[][] => (column ? a.map((v): number[] => [v]) : [a]);
    const check = (
      name: string,
      args: (number | number[][])[],
      want: number | number[][],
    ): void => {
      const fn = bindings[name];
      assert.equal(typeof fn, "function", name);
      assert.ok(fn);
      const actual = fn(...args);
      assert.deepEqual(
        Array.isArray(actual) ? actual.map((r): number => r.length) : [],
        Array.isArray(want) ? want.map((r): number => r.length) : [],
        name,
      );
      assert.equal(
        pack(typeof actual === "number" ? [actual] : actual.flat()),
        pack(typeof want === "number" ? [want] : want.flat()),
        name,
      );
    };
    check("wilson_pressure", [range(comp.flat()), t], f.wilsonPressure(c, t));
    check("wilson_bubble_pressure", [comps, range(x), t], f.wilsonBubblePressure([c, d], x, t));
    check("wilson_dew_pressure", [comps, range(x), t], f.wilsonDewPressure([c, d], x, t));
    check(
      "wilson_bubble_temperature",
      [comps, range(x), t * 1000],
      f.wilsonBubbleTemperature([c, d], x, t * 1000),
    );
    check(
      "wilson_dew_temperature",
      [comps, range(x), t * 1000],
      f.wilsonDewTemperature([c, d], x, t * 1000),
    );
    check(
      "wilson_vapor_fraction",
      [comps, range(x), 250, t * 1000],
      f.wilsonVaporFraction([c, d], x, 250, t * 1000),
    );
    const w = f.wilsonFlash([c, d], x, 250, t * 1000);
    check("wilson_flash", [comps, range(x), 250, t * 1000], [[w.v, ...w.x, ...w.y]]);
    check(
      "ln_phi",
      [mix, range(x), 250, t * 1000, 0.9],
      f.lnPhi(m, x, 250, t * 1000, 0.9).map((v): number[] => [v]),
    );
    check(
      "tangent_plane_distance",
      [mix, range(x), range([0.5, 0.5]), 250, t * 1000],
      f.tangentPlaneDistance(m, x, [0.5, 0.5], 250, t * 1000),
    );
    const s = f.stabilityTest(m, x, 250, t * 1000);
    check("stability_test", [mix, range(x), 250, t * 1000], [[s.tm, ...s.w]]);
    check("saturation_pressure", [2, range(comp.flat()), t], f.saturationPressure(2, c, t));
    check(
      "saturation_z",
      [2, range(comp.flat()), t],
      f.saturationZ(2, c, t).map((v): number[] => [v]),
    );
    check(
      "saturation_temperature",
      [2, range(comp.flat()), t * 1000],
      f.saturationTemperature(2, c, t * 1000),
    );
    const b = f.bubblePressure(m, x, t);
    check("bubble_pressure", [mix, range(x), t], [[b.p, ...b.y]]);
    const dew = f.dewPressure(m, x, t);
    check("dew_pressure", [mix, range(x), t], [[dew.p, ...dew.x]]);
    const flash = f.ptFlash(m, x, 250, t * 1000);
    check(
      "pt_flash",
      [mix, range(x), 250, t * 1000],
      [
        [
          flash.phase,
          flash.v,
          flash.z_liquid,
          flash.z_vapor,
          flash.iterations,
          ...flash.x,
          ...flash.y,
        ],
      ],
    );
  }
});
await test("Given invalid inputs in each module, when called, then Excel NUM names the argument", (): void => {
  for (const [name, args, field] of [
    ["wilson_pressure", [comp, 0], "t"],
    ["ln_phi", [mix, [[0.4, 0.6]], 0, 1e5, 1], "t"],
    ["pt_flash", [mix, [[0.4, 0.6]], 250, -1], "p"],
  ] as const) {
    const fn = bindings[name];
    assert.ok(fn, name);
    assert.throws((): unknown => fn(...args), new RegExp(`#NUM!.*${field}`));
  }
});
