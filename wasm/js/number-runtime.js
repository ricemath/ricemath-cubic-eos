/** @param {bigint} a @param {bigint} b */
const gcd = (a, b) => {
  while (b !== 0n) [a, b] = [b, a % b];
  return a < 0n ? -a : a;
};

/** @param {bigint} num @param {bigint} [den] */
export const ratio = (num, den = 1n) => {
  if (den === 0n) throw new RangeError("the denominator is zero");
  const d = gcd(num, den) * (den < 0n ? -1n : 1n);
  return Object.freeze({num: num / d, den: den / d});
};
/** @typedef {{num: bigint, den: bigint}} Ratio */
/** @param {Ratio} a @param {Ratio} b */
export const add = (a, b) => ratio(a.num * b.den + b.num * a.den, a.den * b.den);
/** @param {Ratio} a @param {Ratio} b */
export const sub = (a, b) => ratio(a.num * b.den - b.num * a.den, a.den * b.den);
/** @param {Ratio} a @param {Ratio} b */
export const mul = (a, b) => ratio(a.num * b.num, a.den * b.den);
/** @param {Ratio} a @param {Ratio} b */
export const div = (a, b) => ratio(a.num * b.den, a.den * b.num);

/** @param {any} value @returns {Ratio} */
export const inputRatio = value => {
  const r = typeof value === "bigint" ? {num: value, den: 1n} : value;
  if (!r || typeof r.num !== "bigint" || typeof r.den !== "bigint")
    throw new TypeError("expected bigint or { num, den } with bigint parts");
  for (const part of [r.num, r.den])
    if (part < -(1n << 63n) || part >= (1n << 63n)) throw new RangeError("input is outside signed 64-bit range");
  return ratio(r.num, r.den);
};

/** @param {any} value */
export const roundedRatio = value => {
  const r = inputRatio(value);
  if (r.den === 1n && BigInt(Number(r.num)) !== r.num)
    throw new RangeError("integer cannot be represented exactly as a number");
  return Number(r.num) / Number(r.den);
};

/** Convert nested components and arrays at the JavaScript boundary. @param {any} value @param {(v: any) => any} convert @returns {any} */
export const mapReal = (value, convert) => {
  if (Array.isArray(value)) return value.map(v => mapReal(v, convert));
  if (ArrayBuffer.isView(value) && !(value instanceof DataView))
    return Array.from(/** @type {any} */ (value), v => mapReal(v, convert));
  if (value && typeof value === "object" && "tc" in value)
    return {tc: convert(value.tc), pc: convert(value.pc), omega: convert(value.omega)};
  if (value && typeof value === "object" && "comps" in value)
    return {...value, comps: mapReal(value.comps, convert), kij: mapReal(value.kij ?? [], convert)};
  return convert(value);
};
