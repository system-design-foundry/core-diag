import * as __sdf_public_runtime from "@sdf/provenance-runtime-song";
import * as __sdf_dependency_0 from "@sdf/provenance-song";
function sdfValidateString(value: string): void {
  if (typeof value !== "string") throw new TypeError("Expected a string");
  for (let i = 0; i < value.length; i++) {
    const code = value.charCodeAt(i);
    if (code < 0xd800 || code > 0xdfff) continue;
    const next = value.charCodeAt(++i);
    if (code > 0xdbff || !(next >= 0xdc00 && next <= 0xdfff))
      throw new TypeError("Invalid UTF-16");
  }
}
type __SdfMaybe<T> = { readonly sdf_tag: 0 } | { readonly sdf_tag: 1; readonly sdf_payload: T };
type __SdfOutcome<T, E> =
    { readonly sdf_tag: 1; readonly sdf_success: T } |
    { readonly sdf_tag: 2; readonly sdf_failure: E };
declare const __sdf_nominal_brand_2: unique symbol;
interface __sdf_public_type_2 { readonly [__sdf_nominal_brand_2]: never }
const __sdf_nominal_storage_2 = new WeakMap<__sdf_public_type_2, {readonly __sdf_field_0: bigint;
readonly __sdf_field_1: bigint;
}>();
function __sdf_nominal_wrap_2(value: {readonly __sdf_field_0: bigint;
readonly __sdf_field_1: bigint;
}): __sdf_public_type_2 { const carrier = Object.freeze({}) as __sdf_public_type_2; __sdf_nominal_storage_2.set(carrier, value); return carrier; }
function __sdf_nominal_unwrap_2(carrier: __sdf_public_type_2): {readonly __sdf_field_0: bigint;
readonly __sdf_field_1: bigint;
} { if (!__sdf_nominal_storage_2.has(carrier)) throw new TypeError("invalid nominal value"); return __sdf_nominal_storage_2.get(carrier)!; }
declare const __sdf_nominal_brand_4: unique symbol;
interface __sdf_public_type_4 { readonly [__sdf_nominal_brand_4]: never }
const __sdf_nominal_storage_4 = new WeakMap<__sdf_public_type_4, {readonly __sdf_field_3: bigint;
}>();
function __sdf_nominal_wrap_4(value: {readonly __sdf_field_3: bigint;
}): __sdf_public_type_4 { const carrier = Object.freeze({}) as __sdf_public_type_4; __sdf_nominal_storage_4.set(carrier, value); return carrier; }
function __sdf_nominal_unwrap_4(carrier: __sdf_public_type_4): {readonly __sdf_field_3: bigint;
} { if (!__sdf_nominal_storage_4.has(carrier)) throw new TypeError("invalid nominal value"); return __sdf_nominal_storage_4.get(carrier)!; }
declare const __sdf_nominal_brand_7: unique symbol;
interface __sdf_public_type_7 { readonly [__sdf_nominal_brand_7]: never }
const __sdf_nominal_storage_7 = new WeakMap<__sdf_public_type_7,  | { readonly sdf_tag: 6; readonly sdf_payload: __sdf_public_type_2 }
 | { readonly sdf_tag: 7; readonly sdf_payload: __sdf_public_type_4 }
>();
function __sdf_nominal_wrap_7(value:  | { readonly sdf_tag: 6; readonly sdf_payload: __sdf_public_type_2 }
 | { readonly sdf_tag: 7; readonly sdf_payload: __sdf_public_type_4 }
): __sdf_public_type_7 { const carrier = Object.freeze({}) as __sdf_public_type_7; __sdf_nominal_storage_7.set(carrier, value); return carrier; }
function __sdf_nominal_unwrap_7(carrier: __sdf_public_type_7):  | { readonly sdf_tag: 6; readonly sdf_payload: __sdf_public_type_2 }
 | { readonly sdf_tag: 7; readonly sdf_payload: __sdf_public_type_4 }
 { if (!__sdf_nominal_storage_7.has(carrier)) throw new TypeError("invalid nominal value"); return __sdf_nominal_storage_7.get(carrier)!; }
declare const __sdf_nominal_brand_311: unique symbol;
interface __sdf_public_type_311 { readonly [__sdf_nominal_brand_311]: never }
const __sdf_nominal_storage_311 = new WeakMap<__sdf_public_type_311, {readonly __sdf_field_312: string;
readonly __sdf_field_313: string;
}>();
function __sdf_nominal_wrap_311(value: {readonly __sdf_field_312: string;
readonly __sdf_field_313: string;
}): __sdf_public_type_311 { const carrier = Object.freeze({}) as __sdf_public_type_311; __sdf_nominal_storage_311.set(carrier, value); return carrier; }
function __sdf_nominal_unwrap_311(carrier: __sdf_public_type_311): {readonly __sdf_field_312: string;
readonly __sdf_field_313: string;
} { if (!__sdf_nominal_storage_311.has(carrier)) throw new TypeError("invalid nominal value"); return __sdf_nominal_storage_311.get(carrier)!; }
declare const __sdf_nominal_brand_314: unique symbol;
interface __sdf_public_type_314 { readonly [__sdf_nominal_brand_314]: never }
const __sdf_nominal_storage_314 = new WeakMap<__sdf_public_type_314, {readonly __sdf_field_315: string;
readonly __sdf_field_316: __SdfMaybe<string>;
readonly __sdf_field_317: ReadonlyArray<__sdf_public_type_311>;
}>();
function __sdf_nominal_wrap_314(value: {readonly __sdf_field_315: string;
readonly __sdf_field_316: __SdfMaybe<string>;
readonly __sdf_field_317: ReadonlyArray<__sdf_public_type_311>;
}): __sdf_public_type_314 { const carrier = Object.freeze({}) as __sdf_public_type_314; __sdf_nominal_storage_314.set(carrier, value); return carrier; }
function __sdf_nominal_unwrap_314(carrier: __sdf_public_type_314): {readonly __sdf_field_315: string;
readonly __sdf_field_316: __SdfMaybe<string>;
readonly __sdf_field_317: ReadonlyArray<__sdf_public_type_311>;
} { if (!__sdf_nominal_storage_314.has(carrier)) throw new TypeError("invalid nominal value"); return __sdf_nominal_storage_314.get(carrier)!; }
declare const __sdf_nominal_brand_318: unique symbol;
interface __sdf_public_type_318 { readonly [__sdf_nominal_brand_318]: never }
const __sdf_nominal_storage_318 = new WeakMap<__sdf_public_type_318, {readonly __sdf_field_319: __sdf_public_type_690;
readonly __sdf_field_320: __SdfMaybe<__sdf_public_type_314>;
}>();
function __sdf_nominal_wrap_318(value: {readonly __sdf_field_319: __sdf_public_type_690;
readonly __sdf_field_320: __SdfMaybe<__sdf_public_type_314>;
}): __sdf_public_type_318 { const carrier = Object.freeze({}) as __sdf_public_type_318; __sdf_nominal_storage_318.set(carrier, value); return carrier; }
function __sdf_nominal_unwrap_318(carrier: __sdf_public_type_318): {readonly __sdf_field_319: __sdf_public_type_690;
readonly __sdf_field_320: __SdfMaybe<__sdf_public_type_314>;
} { if (!__sdf_nominal_storage_318.has(carrier)) throw new TypeError("invalid nominal value"); return __sdf_nominal_storage_318.get(carrier)!; }
declare const __sdf_nominal_brand_321: unique symbol;
interface __sdf_public_type_321 { readonly [__sdf_nominal_brand_321]: never }
const __sdf_nominal_storage_321 = new WeakMap<__sdf_public_type_321, {readonly __sdf_field_322: __sdf_public_type_690;
readonly __sdf_field_323: string;
}>();
function __sdf_nominal_wrap_321(value: {readonly __sdf_field_322: __sdf_public_type_690;
readonly __sdf_field_323: string;
}): __sdf_public_type_321 { const carrier = Object.freeze({}) as __sdf_public_type_321; __sdf_nominal_storage_321.set(carrier, value); return carrier; }
function __sdf_nominal_unwrap_321(carrier: __sdf_public_type_321): {readonly __sdf_field_322: __sdf_public_type_690;
readonly __sdf_field_323: string;
} { if (!__sdf_nominal_storage_321.has(carrier)) throw new TypeError("invalid nominal value"); return __sdf_nominal_storage_321.get(carrier)!; }
declare const __sdf_nominal_brand_324: unique symbol;
interface __sdf_public_type_324 { readonly [__sdf_nominal_brand_324]: never }
const __sdf_nominal_storage_324 = new WeakMap<__sdf_public_type_324, {readonly __sdf_field_325: __sdf_public_type_314;
readonly __sdf_field_326: ReadonlyArray<__sdf_public_type_321>;
}>();
function __sdf_nominal_wrap_324(value: {readonly __sdf_field_325: __sdf_public_type_314;
readonly __sdf_field_326: ReadonlyArray<__sdf_public_type_321>;
}): __sdf_public_type_324 { const carrier = Object.freeze({}) as __sdf_public_type_324; __sdf_nominal_storage_324.set(carrier, value); return carrier; }
function __sdf_nominal_unwrap_324(carrier: __sdf_public_type_324): {readonly __sdf_field_325: __sdf_public_type_314;
readonly __sdf_field_326: ReadonlyArray<__sdf_public_type_321>;
} { if (!__sdf_nominal_storage_324.has(carrier)) throw new TypeError("invalid nominal value"); return __sdf_nominal_storage_324.get(carrier)!; }
declare const __sdf_nominal_brand_327: unique symbol;
interface __sdf_public_type_327 { readonly [__sdf_nominal_brand_327]: never }
const __sdf_nominal_storage_327 = new WeakMap<__sdf_public_type_327, {readonly __sdf_field_328: string;
readonly __sdf_field_329: __SdfMaybe<string>;
readonly __sdf_field_330: __sdf_public_type_314;
readonly __sdf_field_331: __SdfMaybe<__sdf_public_type_690>;
readonly __sdf_field_332: ReadonlyArray<__sdf_public_type_318>;
readonly __sdf_field_333: ReadonlyArray<__sdf_public_type_314>;
readonly __sdf_field_334: ReadonlyArray<__sdf_public_type_324>;
}>();
function __sdf_nominal_wrap_327(value: {readonly __sdf_field_328: string;
readonly __sdf_field_329: __SdfMaybe<string>;
readonly __sdf_field_330: __sdf_public_type_314;
readonly __sdf_field_331: __SdfMaybe<__sdf_public_type_690>;
readonly __sdf_field_332: ReadonlyArray<__sdf_public_type_318>;
readonly __sdf_field_333: ReadonlyArray<__sdf_public_type_314>;
readonly __sdf_field_334: ReadonlyArray<__sdf_public_type_324>;
}): __sdf_public_type_327 { const carrier = Object.freeze({}) as __sdf_public_type_327; __sdf_nominal_storage_327.set(carrier, value); return carrier; }
function __sdf_nominal_unwrap_327(carrier: __sdf_public_type_327): {readonly __sdf_field_328: string;
readonly __sdf_field_329: __SdfMaybe<string>;
readonly __sdf_field_330: __sdf_public_type_314;
readonly __sdf_field_331: __SdfMaybe<__sdf_public_type_690>;
readonly __sdf_field_332: ReadonlyArray<__sdf_public_type_318>;
readonly __sdf_field_333: ReadonlyArray<__sdf_public_type_314>;
readonly __sdf_field_334: ReadonlyArray<__sdf_public_type_324>;
} { if (!__sdf_nominal_storage_327.has(carrier)) throw new TypeError("invalid nominal value"); return __sdf_nominal_storage_327.get(carrier)!; }
declare const __sdf_nominal_brand_335: unique symbol;
interface __sdf_public_type_335 { readonly [__sdf_nominal_brand_335]: never }
const __sdf_nominal_storage_335 = new WeakMap<__sdf_public_type_335, {readonly __sdf_field_336: ReadonlyArray<__sdf_public_type_327>;
}>();
function __sdf_nominal_wrap_335(value: {readonly __sdf_field_336: ReadonlyArray<__sdf_public_type_327>;
}): __sdf_public_type_335 { const carrier = Object.freeze({}) as __sdf_public_type_335; __sdf_nominal_storage_335.set(carrier, value); return carrier; }
function __sdf_nominal_unwrap_335(carrier: __sdf_public_type_335): {readonly __sdf_field_336: ReadonlyArray<__sdf_public_type_327>;
} { if (!__sdf_nominal_storage_335.has(carrier)) throw new TypeError("invalid nominal value"); return __sdf_nominal_storage_335.get(carrier)!; }
declare const __sdf_nominal_brand_337: unique symbol;
interface __sdf_public_type_337 { readonly [__sdf_nominal_brand_337]: never }
const __sdf_nominal_storage_337 = new WeakMap<__sdf_public_type_337, {readonly __sdf_field_338: string;
readonly __sdf_field_339: Uint8Array;
}>();
function __sdf_nominal_wrap_337(value: {readonly __sdf_field_338: string;
readonly __sdf_field_339: Uint8Array;
}): __sdf_public_type_337 { const carrier = Object.freeze({}) as __sdf_public_type_337; __sdf_nominal_storage_337.set(carrier, value); return carrier; }
function __sdf_nominal_unwrap_337(carrier: __sdf_public_type_337): {readonly __sdf_field_338: string;
readonly __sdf_field_339: Uint8Array;
} { if (!__sdf_nominal_storage_337.has(carrier)) throw new TypeError("invalid nominal value"); return __sdf_nominal_storage_337.get(carrier)!; }
declare const __sdf_nominal_brand_340: unique symbol;
interface __sdf_public_type_340 { readonly [__sdf_nominal_brand_340]: never }
const __sdf_nominal_storage_340 = new WeakMap<__sdf_public_type_340, {readonly __sdf_field_341: __sdf_public_type_690;
readonly __sdf_field_342: __SdfMaybe<__sdf_public_type_690>;
}>();
function __sdf_nominal_wrap_340(value: {readonly __sdf_field_341: __sdf_public_type_690;
readonly __sdf_field_342: __SdfMaybe<__sdf_public_type_690>;
}): __sdf_public_type_340 { const carrier = Object.freeze({}) as __sdf_public_type_340; __sdf_nominal_storage_340.set(carrier, value); return carrier; }
function __sdf_nominal_unwrap_340(carrier: __sdf_public_type_340): {readonly __sdf_field_341: __sdf_public_type_690;
readonly __sdf_field_342: __SdfMaybe<__sdf_public_type_690>;
} { if (!__sdf_nominal_storage_340.has(carrier)) throw new TypeError("invalid nominal value"); return __sdf_nominal_storage_340.get(carrier)!; }
declare const __sdf_nominal_brand_688: unique symbol;
interface __sdf_public_type_688 { readonly [__sdf_nominal_brand_688]: never }
const __sdf_nominal_storage_688 = new WeakMap<__sdf_public_type_688, {readonly __sdf_field_705: string;
readonly __sdf_field_706: string;
readonly __sdf_field_707: string;
}>();
function __sdf_nominal_wrap_688(value: {readonly __sdf_field_705: string;
readonly __sdf_field_706: string;
readonly __sdf_field_707: string;
}): __sdf_public_type_688 { const carrier = Object.freeze({}) as __sdf_public_type_688; __sdf_nominal_storage_688.set(carrier, value); return carrier; }
function __sdf_nominal_unwrap_688(carrier: __sdf_public_type_688): {readonly __sdf_field_705: string;
readonly __sdf_field_706: string;
readonly __sdf_field_707: string;
} { if (!__sdf_nominal_storage_688.has(carrier)) throw new TypeError("invalid nominal value"); return __sdf_nominal_storage_688.get(carrier)!; }
declare const __sdf_nominal_brand_689: unique symbol;
interface __sdf_public_type_689 { readonly [__sdf_nominal_brand_689]: never }
const __sdf_nominal_storage_689 = new WeakMap<__sdf_public_type_689, {readonly __sdf_field_708: __sdf_public_type_688;
readonly __sdf_field_709: string;
readonly __sdf_field_710: ReadonlyArray<__sdf_public_type_690>;
readonly __sdf_field_711: ReadonlyArray<__sdf_public_type_692>;
}>();
function __sdf_nominal_wrap_689(value: {readonly __sdf_field_708: __sdf_public_type_688;
readonly __sdf_field_709: string;
readonly __sdf_field_710: ReadonlyArray<__sdf_public_type_690>;
readonly __sdf_field_711: ReadonlyArray<__sdf_public_type_692>;
}): __sdf_public_type_689 { const carrier = Object.freeze({}) as __sdf_public_type_689; __sdf_nominal_storage_689.set(carrier, value); return carrier; }
function __sdf_nominal_unwrap_689(carrier: __sdf_public_type_689): {readonly __sdf_field_708: __sdf_public_type_688;
readonly __sdf_field_709: string;
readonly __sdf_field_710: ReadonlyArray<__sdf_public_type_690>;
readonly __sdf_field_711: ReadonlyArray<__sdf_public_type_692>;
} { if (!__sdf_nominal_storage_689.has(carrier)) throw new TypeError("invalid nominal value"); return __sdf_nominal_storage_689.get(carrier)!; }
declare const __sdf_nominal_brand_690: unique symbol;
interface __sdf_public_type_690 { readonly [__sdf_nominal_brand_690]: never }
const __sdf_nominal_storage_690 = new WeakMap<__sdf_public_type_690, {readonly __sdf_field_712: string;
readonly __sdf_field_713: bigint;
readonly __sdf_field_714: bigint;
readonly __sdf_field_715: __SdfMaybe<__sdf_public_type_693>;
readonly __sdf_field_716: Uint8Array;
}>();
function __sdf_nominal_wrap_690(value: {readonly __sdf_field_712: string;
readonly __sdf_field_713: bigint;
readonly __sdf_field_714: bigint;
readonly __sdf_field_715: __SdfMaybe<__sdf_public_type_693>;
readonly __sdf_field_716: Uint8Array;
}): __sdf_public_type_690 { const carrier = Object.freeze({}) as __sdf_public_type_690; __sdf_nominal_storage_690.set(carrier, value); return carrier; }
function __sdf_nominal_unwrap_690(carrier: __sdf_public_type_690): {readonly __sdf_field_712: string;
readonly __sdf_field_713: bigint;
readonly __sdf_field_714: bigint;
readonly __sdf_field_715: __SdfMaybe<__sdf_public_type_693>;
readonly __sdf_field_716: Uint8Array;
} { if (!__sdf_nominal_storage_690.has(carrier)) throw new TypeError("invalid nominal value"); return __sdf_nominal_storage_690.get(carrier)!; }
declare const __sdf_nominal_brand_691: unique symbol;
interface __sdf_public_type_691 { readonly [__sdf_nominal_brand_691]: never }
const __sdf_nominal_storage_691 = new WeakMap<__sdf_public_type_691, {readonly __sdf_field_717: bigint;
readonly __sdf_field_718: bigint;
readonly __sdf_field_719: bigint;
}>();
function __sdf_nominal_wrap_691(value: {readonly __sdf_field_717: bigint;
readonly __sdf_field_718: bigint;
readonly __sdf_field_719: bigint;
}): __sdf_public_type_691 { const carrier = Object.freeze({}) as __sdf_public_type_691; __sdf_nominal_storage_691.set(carrier, value); return carrier; }
function __sdf_nominal_unwrap_691(carrier: __sdf_public_type_691): {readonly __sdf_field_717: bigint;
readonly __sdf_field_718: bigint;
readonly __sdf_field_719: bigint;
} { if (!__sdf_nominal_storage_691.has(carrier)) throw new TypeError("invalid nominal value"); return __sdf_nominal_storage_691.get(carrier)!; }
declare const __sdf_nominal_brand_692: unique symbol;
interface __sdf_public_type_692 { readonly [__sdf_nominal_brand_692]: never }
const __sdf_nominal_storage_692 = new WeakMap<__sdf_public_type_692, {readonly __sdf_field_720: string;
readonly __sdf_field_721: __sdf_public_type_688;
}>();
function __sdf_nominal_wrap_692(value: {readonly __sdf_field_720: string;
readonly __sdf_field_721: __sdf_public_type_688;
}): __sdf_public_type_692 { const carrier = Object.freeze({}) as __sdf_public_type_692; __sdf_nominal_storage_692.set(carrier, value); return carrier; }
function __sdf_nominal_unwrap_692(carrier: __sdf_public_type_692): {readonly __sdf_field_720: string;
readonly __sdf_field_721: __sdf_public_type_688;
} { if (!__sdf_nominal_storage_692.has(carrier)) throw new TypeError("invalid nominal value"); return __sdf_nominal_storage_692.get(carrier)!; }
declare const __sdf_nominal_brand_693: unique symbol;
interface __sdf_public_type_693 { readonly [__sdf_nominal_brand_693]: never }
const __sdf_nominal_storage_693 = new WeakMap<__sdf_public_type_693, {readonly __sdf_field_722: __sdf_public_type_691;
readonly __sdf_field_723: __sdf_public_type_691;
}>();
function __sdf_nominal_wrap_693(value: {readonly __sdf_field_722: __sdf_public_type_691;
readonly __sdf_field_723: __sdf_public_type_691;
}): __sdf_public_type_693 { const carrier = Object.freeze({}) as __sdf_public_type_693; __sdf_nominal_storage_693.set(carrier, value); return carrier; }
function __sdf_nominal_unwrap_693(carrier: __sdf_public_type_693): {readonly __sdf_field_722: __sdf_public_type_691;
readonly __sdf_field_723: __sdf_public_type_691;
} { if (!__sdf_nominal_storage_693.has(carrier)) throw new TypeError("invalid nominal value"); return __sdf_nominal_storage_693.get(carrier)!; }
function __sdf_shift_count(count: number, width: number): number {
    if (!Number.isInteger(count) || count < 0 || count >= width) throw new RangeError("integer shift out of range");
    return count;
}
function __sdf_u8(value: number): number {
    if (!Number.isInteger(value) || value < 0 || value > 255) throw new RangeError("integer overflow");
    return value;
}
function __sdf_i8(value: number): number {
    if (!Number.isInteger(value) || value < -128 || value > 127) throw new RangeError("integer overflow");
    return value;
}
function __sdf_i16(value: number): number {
    if (!Number.isInteger(value) || value < -32768 || value > 32767) throw new RangeError("integer overflow");
    return value;
}
function __sdf_u16(value: number): number {
    if (!Number.isInteger(value) || value < 0 || value > 65535) throw new RangeError("integer overflow");
    return value;
}
function __sdf_i32(value: number): number {
    if (!Number.isInteger(value) || value < -2147483648 || value > 2147483647) throw new RangeError("integer overflow");
    return value;
}
function __sdf_u32(value: number): number {
    if (!Number.isInteger(value) || value < 0 || value > 4294967295) throw new RangeError("integer overflow");
    return value;
}
function __sdf_integer_op(left: bigint, right: bigint, operation: string, minimum: bigint): bigint {
    if ((operation === "/" || operation === "%") && left === minimum && right === -1n)
        throw new RangeError("integer overflow");
    switch (operation) {
        case "+": return left + right;
        case "-": return left - right;
        case "*": return left * right;
        case "/": return left / right;
        default: return left % right;
    }
}
function __sdf_i64(value: bigint): bigint {
    if (typeof value !== "bigint" || value < -9223372036854775808n || value > 9223372036854775807n)
        throw new RangeError("integer overflow");
    return value;
}
function __sdf_u64(value: bigint): bigint {
    if (typeof value !== "bigint" || value < 0n || value > 18446744073709551615n)
        throw new RangeError("integer overflow");
    return value;
}
const __sdf_i128_min = -(1n << 127n);
function __sdf_i128(value: bigint): bigint {
    if (typeof value !== "bigint" || value < __sdf_i128_min || value >= -__sdf_i128_min)
        throw new RangeError("integer overflow");
    return value;
}
function __sdf_u128(value: bigint): bigint {
    if (typeof value !== "bigint" || value < 0n || value >= (1n << 128n))
        throw new RangeError("integer overflow");
    return value;
}

function __sdf_f64(value: number): number {
    if (typeof value !== "number") throw new TypeError("expected floating point number");
    return Number.isNaN(value) ? NaN : value;
}
function __sdf_f32(value: number): number { return Math.fround(__sdf_f64(value)); }
function __sdf_float_nan(value: number): boolean { return Number.isNaN(value); }
function __sdf_float_infinite(value: number): boolean { return value === Infinity || value === -Infinity; }
function __sdf_float_finite(value: number): boolean { return Number.isFinite(value); }
function __sdf_float_negative(value: number): boolean { return value < 0 || Object.is(value, -0); }
function __sdf_float_to_integer(value: number, lower: number, upper: number): number {
    const truncated = Math.trunc(value);
    if (!(truncated >= lower && truncated < upper)) throw new RangeError("floating conversion out of range");
    return truncated === 0 ? 0 : truncated;
}
function __sdf_integer_float(value: number | bigint, precision: number): number {
    const integer = BigInt(value);
    const magnitude = integer < 0n ? -integer : integer;
    const shift = Math.max(0, magnitude.toString(2).length - precision);
    let significant = magnitude >> BigInt(shift);
    if (shift > 0) {
        const discarded = magnitude - (significant << BigInt(shift));
        const half = 1n << BigInt(shift - 1);
        if (discarded > half || (discarded === half && (significant & 1n) !== 0n)) significant++;
    }
    const rounded = Number(significant) * 2 ** shift;
    return integer < 0n ? -rounded : rounded;
}
function __sdf_float32_from_bits(bits: number): number {
    const view = new DataView(new ArrayBuffer(4));
    view.setUint32(0, bits);
    return __sdf_f32(view.getFloat32(0));
}
function __sdf_float64_from_bits(bits: bigint): number {
    const view = new DataView(new ArrayBuffer(8));
    view.setBigUint64(0, bits);
    return __sdf_f64(view.getFloat64(0));
}
function sdfCharacter(value: number): number {
    if (!Number.isInteger(value) || value < 0 || value > 0x10ffff || (value >= 0xd800 && value <= 0xdfff)) {
        throw new RangeError("invalid Unicode scalar");
    }
    return value;
}
function __sdf_bytes_len(value: Uint8Array): bigint { return BigInt(value.length); }
function __sdf_bytes_read(value: Uint8Array, index: bigint): number {
    if (index >= BigInt(value.length)) throw new RangeError("byte index out of range");
    return value[Number(index)];
}
function __sdf_bytes_copy(value: Uint8Array): Uint8Array {
    if (!(value instanceof Uint8Array)) throw new TypeError("expected Uint8Array");
    return new Uint8Array(value);
}
function __sdf_bytes_slice(value: Uint8Array, offset: bigint, length: bigint): Uint8Array {
    const size = BigInt(value.length);
    if (offset > size || length > size - offset) throw new RangeError("byte slice out of range");
    return value.slice(Number(offset), Number(offset + length));
}
function __sdf_bytes_concat(left: Uint8Array, right: Uint8Array): Uint8Array {
    const result = new Uint8Array(left.length + right.length);
    result.set(left);
    result.set(right, left.length);
    return result;
}
function __sdf_bytes_equal(left: Uint8Array, right: Uint8Array): boolean {
    if (left.length !== right.length) return false;
    for (let i = 0; i < left.length; i++) if (left[i] !== right[i]) return false;
    return true;
}
function __sdf_bytes_allocate(length: bigint): Uint8Array {
    if (length < 0n || length > __sdf_maxAllocationBytes || length > BigInt(Number.MAX_SAFE_INTEGER))
        throw new RangeError("byte allocation out of range");
    return new Uint8Array(Number(length));
}
function __sdf_bytes_buffer_len(value: Uint8Array): bigint { return __sdf_bytes_len(value); }
function __sdf_bytes_buffer_read(index: bigint, value: Uint8Array): number { return __sdf_bytes_read(value, index); }
function __sdf_bytes_buffer_write(value: Uint8Array, index: bigint, item: number): void {
    if (index < 0n || index >= BigInt(value.length)) throw new RangeError("byte index out of range");
    value[Number(index)] = item;
}
function __sdf_bytes_buffer_slice(value: Uint8Array, offset: bigint, length: bigint): Uint8Array {
    const size = BigInt(value.length);
    if (offset < 0n || length < 0n || offset > size || length > size - offset)
        throw new RangeError("byte slice out of range");
    return value.subarray(Number(offset), Number(offset + length));
}
function __sdf_bytes_concat_buffer(left: Uint8Array, right: Uint8Array): Uint8Array {
    return __sdf_bytes_concat(left, right);
}

function __sdf_maybe_copy<T>(option: __SdfMaybe<T>, copy: (item:T) => T): __SdfMaybe<T> {
    return option.sdf_tag === 0 ? {sdf_tag:0} : {sdf_tag:1,sdf_payload:copy(option.sdf_payload)};
}
function __sdf_maybe_equal<T>(left: __SdfMaybe<T>, right: __SdfMaybe<T>, same: (a:T,b:T) => boolean): boolean {
    return left.sdf_tag === 0 ? right.sdf_tag === 0 : right.sdf_tag === 1 && same(left.sdf_payload,right.sdf_payload);
}
interface __SdfValueSlot<T> { value: T }

function __sdf_outcome_copy<T,E>(value: __SdfOutcome<T,E>, good: (x:T) => T, bad: (x:E) => E): __SdfOutcome<T,E> {
    switch (value.sdf_tag) {
        case 1: return {sdf_tag: 1, sdf_success: good(value.sdf_success)};
        case 2: return {sdf_tag: 2, sdf_failure: bad(value.sdf_failure)};
        default: throw new TypeError("invalid outcome tag");
    }
}
function __sdf_outcome_equal<T,E>(a: __SdfOutcome<T,E>, b: __SdfOutcome<T,E>,
    good: (x:T,y:T) => boolean, bad: (x:E,y:E) => boolean): boolean {
    return a.sdf_tag === 1 ? b.sdf_tag === 1 && good(a.sdf_success,b.sdf_success) :
        a.sdf_tag === 2 && b.sdf_tag === 2 && bad(a.sdf_failure,b.sdf_failure);
}
class __SdfFunctionReturn {
    constructor(readonly token: symbol, readonly value: unknown) {}
}
class __SdfLoopTransfer {
    constructor(readonly token: symbol, readonly continuing: boolean) {}
}

const __sdf_maxSequenceElements = 18446744073709551615n;
const __sdf_maxAllocationBytes = 18446744073709551615n;
function __sdf_seq_len<T>(items: ReadonlyArray<T>): bigint { return BigInt(items.length); }
function __sdf_seq_read<T>(items: ReadonlyArray<T>, index: bigint): T {
    if (index < 0n || index >= BigInt(items.length)) throw new RangeError("sequence index out of range");
    return items[Number(index)];
}
function __sdf_seq_optional<T>(items: ReadonlyArray<T>, index: bigint): __SdfMaybe<T> {
    return index >= 0n && index < BigInt(items.length) ? {sdf_tag: 1, sdf_payload: items[Number(index)]} : {sdf_tag: 0};
}
function __sdf_seq_or_else<T>(items: ReadonlyArray<T>, index: bigint, otherwise: () => T): T {
    return index >= 0n && index < BigInt(items.length) ? items[Number(index)] : otherwise();
}
function __sdf_seq_generate<T>(count: bigint, element: (index: bigint) => T): ReadonlyArray<T> {
    if (count < 0n || count > 0xffff_ffffn || count > __sdf_maxSequenceElements
        || count > __sdf_maxAllocationBytes / 8n) throw new RangeError("sequence length out of range");
    const items = new Array<T>(Number(count));
    for (let i = 0; i < items.length; i++) items[i] = element(BigInt(i));
    return items;
}
function __sdf_seq_copy<T>(items: ReadonlyArray<T>, copy: (item: T) => T): ReadonlyArray<T> {
    return Array.from(items, copy);
}
function __sdf_seq_equal<T>(left: ReadonlyArray<T>, right: ReadonlyArray<T>, same: (a:T,b:T) => boolean): boolean {
    return left.length === right.length && left.every((item,i) => same(item,right[i]));
}
function __sdf_project_slot<A,B>(slot: __SdfValueSlot<A>,
    read: (parent: A) => B, replace: (parent: A, value: B) => A): __SdfValueSlot<B> {
    return { get value() { return read(slot.value); }, set value(value) { slot.value = replace(slot.value, value); } };
}
function __sdf_seq_replace<T>(values: ReadonlyArray<T>, index: bigint, value: T): ReadonlyArray<T> {
    if (index < 0n || index >= BigInt(values.length)) throw new RangeError("sequence index out of range");
    const result = values.slice();
    result[Number(index)] = value;
    return result;
}

function __sdf_nominal_equal_2(sdf_left: __sdf_public_type_2, sdf_right: __sdf_public_type_2): boolean {
    return true && ((__sdf_nominal_unwrap_2(sdf_left)).__sdf_field_0 === (__sdf_nominal_unwrap_2(sdf_right)).__sdf_field_0) && ((__sdf_nominal_unwrap_2(sdf_left)).__sdf_field_1 === (__sdf_nominal_unwrap_2(sdf_right)).__sdf_field_1);
  }
function __sdf_nominal_equal_4(sdf_left: __sdf_public_type_4, sdf_right: __sdf_public_type_4): boolean {
    return true && ((__sdf_nominal_unwrap_4(sdf_left)).__sdf_field_3 === (__sdf_nominal_unwrap_4(sdf_right)).__sdf_field_3);
  }
function __sdf_nominal_equal_7(sdf_left: __sdf_public_type_7, sdf_right: __sdf_public_type_7): boolean {
    const sdf_first = __sdf_nominal_unwrap_7(sdf_left);
    const sdf_second = __sdf_nominal_unwrap_7(sdf_right);
switch ((sdf_first).sdf_tag) {
case 6: return (sdf_second).sdf_tag === 6 && __sdf_nominal_equal_2((sdf_first).sdf_payload, (sdf_second).sdf_payload);
case 7: return (sdf_second).sdf_tag === 7 && __sdf_nominal_equal_4((sdf_first).sdf_payload, (sdf_second).sdf_payload);
}
return false;
  }
function __sdf_nominal_equal_311(sdf_left: __sdf_public_type_311, sdf_right: __sdf_public_type_311): boolean {
    return true && ((__sdf_nominal_unwrap_311(sdf_left)).__sdf_field_312 === (__sdf_nominal_unwrap_311(sdf_right)).__sdf_field_312) && ((__sdf_nominal_unwrap_311(sdf_left)).__sdf_field_313 === (__sdf_nominal_unwrap_311(sdf_right)).__sdf_field_313);
  }
function __sdf_nominal_equal_314(sdf_left: __sdf_public_type_314, sdf_right: __sdf_public_type_314): boolean {
    return true && ((__sdf_nominal_unwrap_314(sdf_left)).__sdf_field_315 === (__sdf_nominal_unwrap_314(sdf_right)).__sdf_field_315) && __sdf_maybe_equal((__sdf_nominal_unwrap_314(sdf_left)).__sdf_field_316, (__sdf_nominal_unwrap_314(sdf_right)).__sdf_field_316, (__sdf_a_0: string, __sdf_b_0: string): boolean => {
    return (__sdf_a_0 === __sdf_b_0);
}) && __sdf_seq_equal((__sdf_nominal_unwrap_314(sdf_left)).__sdf_field_317, (__sdf_nominal_unwrap_314(sdf_right)).__sdf_field_317, (__sdf_a_0: __sdf_public_type_311, __sdf_b_0: __sdf_public_type_311): boolean => {
    return __sdf_nominal_equal_311(__sdf_a_0, __sdf_b_0);
});
  }
function __sdf_nominal_equal_318(sdf_left: __sdf_public_type_318, sdf_right: __sdf_public_type_318): boolean {
    return true && __sdf_nominal_equal_690((__sdf_nominal_unwrap_318(sdf_left)).__sdf_field_319, (__sdf_nominal_unwrap_318(sdf_right)).__sdf_field_319) && __sdf_maybe_equal((__sdf_nominal_unwrap_318(sdf_left)).__sdf_field_320, (__sdf_nominal_unwrap_318(sdf_right)).__sdf_field_320, (__sdf_a_0: __sdf_public_type_314, __sdf_b_0: __sdf_public_type_314): boolean => {
    return __sdf_nominal_equal_314(__sdf_a_0, __sdf_b_0);
});
  }
function __sdf_nominal_equal_321(sdf_left: __sdf_public_type_321, sdf_right: __sdf_public_type_321): boolean {
    return true && __sdf_nominal_equal_690((__sdf_nominal_unwrap_321(sdf_left)).__sdf_field_322, (__sdf_nominal_unwrap_321(sdf_right)).__sdf_field_322) && ((__sdf_nominal_unwrap_321(sdf_left)).__sdf_field_323 === (__sdf_nominal_unwrap_321(sdf_right)).__sdf_field_323);
  }
function __sdf_nominal_equal_324(sdf_left: __sdf_public_type_324, sdf_right: __sdf_public_type_324): boolean {
    return true && __sdf_nominal_equal_314((__sdf_nominal_unwrap_324(sdf_left)).__sdf_field_325, (__sdf_nominal_unwrap_324(sdf_right)).__sdf_field_325) && __sdf_seq_equal((__sdf_nominal_unwrap_324(sdf_left)).__sdf_field_326, (__sdf_nominal_unwrap_324(sdf_right)).__sdf_field_326, (__sdf_a_0: __sdf_public_type_321, __sdf_b_0: __sdf_public_type_321): boolean => {
    return __sdf_nominal_equal_321(__sdf_a_0, __sdf_b_0);
});
  }
function __sdf_nominal_equal_327(sdf_left: __sdf_public_type_327, sdf_right: __sdf_public_type_327): boolean {
    return true && ((__sdf_nominal_unwrap_327(sdf_left)).__sdf_field_328 === (__sdf_nominal_unwrap_327(sdf_right)).__sdf_field_328) && __sdf_maybe_equal((__sdf_nominal_unwrap_327(sdf_left)).__sdf_field_329, (__sdf_nominal_unwrap_327(sdf_right)).__sdf_field_329, (__sdf_a_0: string, __sdf_b_0: string): boolean => {
    return (__sdf_a_0 === __sdf_b_0);
}) && __sdf_nominal_equal_314((__sdf_nominal_unwrap_327(sdf_left)).__sdf_field_330, (__sdf_nominal_unwrap_327(sdf_right)).__sdf_field_330) && __sdf_maybe_equal((__sdf_nominal_unwrap_327(sdf_left)).__sdf_field_331, (__sdf_nominal_unwrap_327(sdf_right)).__sdf_field_331, (__sdf_a_0: __sdf_public_type_690, __sdf_b_0: __sdf_public_type_690): boolean => {
    return __sdf_nominal_equal_690(__sdf_a_0, __sdf_b_0);
}) && __sdf_seq_equal((__sdf_nominal_unwrap_327(sdf_left)).__sdf_field_332, (__sdf_nominal_unwrap_327(sdf_right)).__sdf_field_332, (__sdf_a_0: __sdf_public_type_318, __sdf_b_0: __sdf_public_type_318): boolean => {
    return __sdf_nominal_equal_318(__sdf_a_0, __sdf_b_0);
}) && __sdf_seq_equal((__sdf_nominal_unwrap_327(sdf_left)).__sdf_field_333, (__sdf_nominal_unwrap_327(sdf_right)).__sdf_field_333, (__sdf_a_0: __sdf_public_type_314, __sdf_b_0: __sdf_public_type_314): boolean => {
    return __sdf_nominal_equal_314(__sdf_a_0, __sdf_b_0);
}) && __sdf_seq_equal((__sdf_nominal_unwrap_327(sdf_left)).__sdf_field_334, (__sdf_nominal_unwrap_327(sdf_right)).__sdf_field_334, (__sdf_a_0: __sdf_public_type_324, __sdf_b_0: __sdf_public_type_324): boolean => {
    return __sdf_nominal_equal_324(__sdf_a_0, __sdf_b_0);
});
  }
function __sdf_nominal_equal_335(sdf_left: __sdf_public_type_335, sdf_right: __sdf_public_type_335): boolean {
    return true && __sdf_seq_equal((__sdf_nominal_unwrap_335(sdf_left)).__sdf_field_336, (__sdf_nominal_unwrap_335(sdf_right)).__sdf_field_336, (__sdf_a_0: __sdf_public_type_327, __sdf_b_0: __sdf_public_type_327): boolean => {
    return __sdf_nominal_equal_327(__sdf_a_0, __sdf_b_0);
});
  }
function __sdf_nominal_equal_337(sdf_left: __sdf_public_type_337, sdf_right: __sdf_public_type_337): boolean {
    return true && ((__sdf_nominal_unwrap_337(sdf_left)).__sdf_field_338 === (__sdf_nominal_unwrap_337(sdf_right)).__sdf_field_338) && __sdf_bytes_equal((__sdf_nominal_unwrap_337(sdf_left)).__sdf_field_339, (__sdf_nominal_unwrap_337(sdf_right)).__sdf_field_339);
  }
function __sdf_nominal_equal_340(sdf_left: __sdf_public_type_340, sdf_right: __sdf_public_type_340): boolean {
    return true && __sdf_nominal_equal_690((__sdf_nominal_unwrap_340(sdf_left)).__sdf_field_341, (__sdf_nominal_unwrap_340(sdf_right)).__sdf_field_341) && __sdf_maybe_equal((__sdf_nominal_unwrap_340(sdf_left)).__sdf_field_342, (__sdf_nominal_unwrap_340(sdf_right)).__sdf_field_342, (__sdf_a_0: __sdf_public_type_690, __sdf_b_0: __sdf_public_type_690): boolean => {
    return __sdf_nominal_equal_690(__sdf_a_0, __sdf_b_0);
});
  }
function __sdf_nominal_equal_688(sdf_left: __sdf_public_type_688, sdf_right: __sdf_public_type_688): boolean {
    return true && ((__sdf_nominal_unwrap_688(sdf_left)).__sdf_field_705 === (__sdf_nominal_unwrap_688(sdf_right)).__sdf_field_705) && ((__sdf_nominal_unwrap_688(sdf_left)).__sdf_field_706 === (__sdf_nominal_unwrap_688(sdf_right)).__sdf_field_706) && ((__sdf_nominal_unwrap_688(sdf_left)).__sdf_field_707 === (__sdf_nominal_unwrap_688(sdf_right)).__sdf_field_707);
  }
function __sdf_nominal_equal_689(sdf_left: __sdf_public_type_689, sdf_right: __sdf_public_type_689): boolean {
    return true && __sdf_nominal_equal_688((__sdf_nominal_unwrap_689(sdf_left)).__sdf_field_708, (__sdf_nominal_unwrap_689(sdf_right)).__sdf_field_708) && ((__sdf_nominal_unwrap_689(sdf_left)).__sdf_field_709 === (__sdf_nominal_unwrap_689(sdf_right)).__sdf_field_709) && __sdf_seq_equal((__sdf_nominal_unwrap_689(sdf_left)).__sdf_field_710, (__sdf_nominal_unwrap_689(sdf_right)).__sdf_field_710, (__sdf_a_0: __sdf_public_type_690, __sdf_b_0: __sdf_public_type_690): boolean => {
    return __sdf_nominal_equal_690(__sdf_a_0, __sdf_b_0);
}) && __sdf_seq_equal((__sdf_nominal_unwrap_689(sdf_left)).__sdf_field_711, (__sdf_nominal_unwrap_689(sdf_right)).__sdf_field_711, (__sdf_a_0: __sdf_public_type_692, __sdf_b_0: __sdf_public_type_692): boolean => {
    return __sdf_nominal_equal_692(__sdf_a_0, __sdf_b_0);
});
  }
function __sdf_nominal_equal_690(sdf_left: __sdf_public_type_690, sdf_right: __sdf_public_type_690): boolean {
    return true && ((__sdf_nominal_unwrap_690(sdf_left)).__sdf_field_712 === (__sdf_nominal_unwrap_690(sdf_right)).__sdf_field_712) && ((__sdf_nominal_unwrap_690(sdf_left)).__sdf_field_713 === (__sdf_nominal_unwrap_690(sdf_right)).__sdf_field_713) && ((__sdf_nominal_unwrap_690(sdf_left)).__sdf_field_714 === (__sdf_nominal_unwrap_690(sdf_right)).__sdf_field_714) && __sdf_maybe_equal((__sdf_nominal_unwrap_690(sdf_left)).__sdf_field_715, (__sdf_nominal_unwrap_690(sdf_right)).__sdf_field_715, (__sdf_a_0: __sdf_public_type_693, __sdf_b_0: __sdf_public_type_693): boolean => {
    return __sdf_nominal_equal_693(__sdf_a_0, __sdf_b_0);
}) && __sdf_bytes_equal((__sdf_nominal_unwrap_690(sdf_left)).__sdf_field_716, (__sdf_nominal_unwrap_690(sdf_right)).__sdf_field_716);
  }
function __sdf_nominal_equal_691(sdf_left: __sdf_public_type_691, sdf_right: __sdf_public_type_691): boolean {
    return true && ((__sdf_nominal_unwrap_691(sdf_left)).__sdf_field_717 === (__sdf_nominal_unwrap_691(sdf_right)).__sdf_field_717) && ((__sdf_nominal_unwrap_691(sdf_left)).__sdf_field_718 === (__sdf_nominal_unwrap_691(sdf_right)).__sdf_field_718) && ((__sdf_nominal_unwrap_691(sdf_left)).__sdf_field_719 === (__sdf_nominal_unwrap_691(sdf_right)).__sdf_field_719);
  }
function __sdf_nominal_equal_692(sdf_left: __sdf_public_type_692, sdf_right: __sdf_public_type_692): boolean {
    return true && ((__sdf_nominal_unwrap_692(sdf_left)).__sdf_field_720 === (__sdf_nominal_unwrap_692(sdf_right)).__sdf_field_720) && __sdf_nominal_equal_688((__sdf_nominal_unwrap_692(sdf_left)).__sdf_field_721, (__sdf_nominal_unwrap_692(sdf_right)).__sdf_field_721);
  }
function __sdf_nominal_equal_693(sdf_left: __sdf_public_type_693, sdf_right: __sdf_public_type_693): boolean {
    return true && __sdf_nominal_equal_691((__sdf_nominal_unwrap_693(sdf_left)).__sdf_field_722, (__sdf_nominal_unwrap_693(sdf_right)).__sdf_field_722) && __sdf_nominal_equal_691((__sdf_nominal_unwrap_693(sdf_left)).__sdf_field_723, (__sdf_nominal_unwrap_693(sdf_right)).__sdf_field_723);
  }


function __sdf_public_in_690(value: __sdf_dependency_0.Location): __sdf_public_type_690 {
__sdf_public_object(value);
return __sdf_nominal_wrap_690({
__sdf_field_712: __sdf_public_check(value.source, sdfValidateString),
__sdf_field_713: __sdf_public_check(value.start, __sdf_u64),
__sdf_field_714: __sdf_public_check(value.end, __sdf_u64),
__sdf_field_715: __sdf_public_in_maybe(value.text, (value) => __sdf_public_in_693(value)),
__sdf_field_716: __sdf_public_bytes(value.bytes),
});
}
function __sdf_public_out_690(value: __sdf_public_type_690): __sdf_dependency_0.Location {
const payload = __sdf_nominal_unwrap_690(value);
return {
source: payload.__sdf_field_712,
start: payload.__sdf_field_713,
end: payload.__sdf_field_714,
text: __sdf_public_out_maybe(payload.__sdf_field_715, (value) => __sdf_public_out_693(value)),
bytes: __sdf_public_bytes(payload.__sdf_field_716),
};
}

function __sdf_public_in_693(value: __sdf_dependency_0.TextRange): __sdf_public_type_693 {
__sdf_public_object(value);
return __sdf_nominal_wrap_693({
__sdf_field_722: __sdf_public_in_691(value.start),
__sdf_field_723: __sdf_public_in_691(value.end),
});
}
function __sdf_public_out_693(value: __sdf_public_type_693): __sdf_dependency_0.TextRange {
const payload = __sdf_nominal_unwrap_693(value);
return {
start: __sdf_public_out_691(payload.__sdf_field_722),
end: __sdf_public_out_691(payload.__sdf_field_723),
};
}

function __sdf_public_in_691(value: __sdf_dependency_0.Position): __sdf_public_type_691 {
__sdf_public_object(value);
return __sdf_nominal_wrap_691({
__sdf_field_717: __sdf_public_check(value.offset, __sdf_u64),
__sdf_field_718: __sdf_public_check(value.line, __sdf_u64),
__sdf_field_719: __sdf_public_check(value.column, __sdf_u64),
});
}
function __sdf_public_out_691(value: __sdf_public_type_691): __sdf_dependency_0.Position {
const payload = __sdf_nominal_unwrap_691(value);
return {
offset: payload.__sdf_field_717,
line: payload.__sdf_field_718,
column: payload.__sdf_field_719,
};
}


function __sdf_utf8_decode(bytes: Uint8Array): readonly [number, string] {
    const scalars: string[] = [];
    for (let i = 0; i < bytes.length;) {
        const start = i;
        const lead = bytes[i++];
        let width: number, scalar: number, low = 0x80, high = 0xbf;
        if (lead < 0x80) { width = 0; scalar = lead; }
        else if (lead >= 0xc2 && lead <= 0xdf) { width = 1; scalar = lead & 0x1f; }
        else if (lead >= 0xe0 && lead <= 0xef) {
            width = 2; scalar = lead & 0xf;
            if (lead === 0xe0) low = 0xa0;
            if (lead === 0xed) high = 0x9f;
        } else if (lead >= 0xf0 && lead <= 0xf4) {
            width = 3; scalar = lead & 7;
            if (lead === 0xf0) low = 0x90;
            if (lead === 0xf4) high = 0x8f;
        } else return [start, ""];
        if (width > bytes.length - i) return [start, ""];
        for (let j = 0; j < width; j++) {
            const next = bytes[i++];
            if (next < (j === 0 ? low : 0x80) || next > (j === 0 ? high : 0xbf)) return [start, ""];
            scalar = (scalar << 6) | (next & 0x3f);
        }
        scalars.push(String.fromCodePoint(scalar));
    }
    return [-1, scalars.join("")];
}
function __sdf_utf8_length(value: string): bigint {
    let length = 0n;
    for (const scalar of value) {
        const code = scalar.codePointAt(0)!;
        length += code < 0x80 ? 1n : code < 0x800 ? 2n : code < 0x10000 ? 3n : 4n;
    }
    return length;
}
function __sdf_utf8_encode(value: string, length: bigint): Uint8Array {
    const result = new Uint8Array(Number(length));
    let offset = 0;
    for (const scalar of value) {
        const code = scalar.codePointAt(0)!;
        if (code < 0x80) result[offset++] = code;
        else if (code < 0x800) {
            result[offset++] = 0xc0 | (code >> 6);
            result[offset++] = 0x80 | (code & 0x3f);
        } else if (code < 0x10000) {
            result[offset++] = 0xe0 | (code >> 12);
            result[offset++] = 0x80 | ((code >> 6) & 0x3f);
            result[offset++] = 0x80 | (code & 0x3f);
        } else {
            result[offset++] = 0xf0 | (code >> 18);
            result[offset++] = 0x80 | ((code >> 12) & 0x3f);
            result[offset++] = 0x80 | ((code >> 6) & 0x3f);
            result[offset++] = 0x80 | (code & 0x3f);
        }
    }
    return result;
}
function __sdf_public_fn_13(__sdf_p_11: Uint8Array, __sdf_p_12: bigint): __SdfOutcome<string, __sdf_public_type_7> {
    __sdf_u64(__sdf_p_12);
    const __sdf_utf8_byte_count = BigInt(__sdf_p_11.length);
    if (__sdf_utf8_byte_count > __sdf_p_12) {
    return ({sdf_tag: 2, sdf_failure: __sdf_nominal_wrap_7({sdf_tag: 6, sdf_payload: __sdf_nominal_wrap_2({__sdf_field_0: __sdf_utf8_byte_count, __sdf_field_1: __sdf_p_12})})} as __SdfOutcome<string, __sdf_public_type_7>);
    }
    const __sdf_utf8_decoded = __sdf_utf8_decode(__sdf_p_11);
    if (__sdf_utf8_decoded[0] >= 0) {
    return ({sdf_tag: 2, sdf_failure: __sdf_nominal_wrap_7({sdf_tag: 7, sdf_payload: __sdf_nominal_wrap_4({__sdf_field_3: BigInt(__sdf_utf8_decoded[0])})})} as __SdfOutcome<string, __sdf_public_type_7>);
    }
    return ({sdf_tag: 1, sdf_success: __sdf_utf8_decoded[1]} as __SdfOutcome<string, __sdf_public_type_7>);
  }
function __sdf_public_fn_16(__sdf_p_14: string, __sdf_p_15: bigint): __SdfOutcome<Uint8Array, __sdf_public_type_7> {
    sdfValidateString(__sdf_p_14);
    __sdf_u64(__sdf_p_15);
    const __sdf_utf8_byte_count = __sdf_utf8_length(__sdf_p_14);
    if (__sdf_utf8_byte_count > __sdf_p_15) {
    return ({sdf_tag: 2, sdf_failure: __sdf_nominal_wrap_7({sdf_tag: 6, sdf_payload: __sdf_nominal_wrap_2({__sdf_field_0: __sdf_utf8_byte_count, __sdf_field_1: __sdf_p_15})})} as __SdfOutcome<Uint8Array, __sdf_public_type_7>);
    }
    return ({sdf_tag: 1, sdf_success: __sdf_utf8_encode(__sdf_p_14, __sdf_utf8_byte_count)} as __SdfOutcome<Uint8Array, __sdf_public_type_7>);
  }
function __sdf_public_fn_343(__sdf_p_18: string, __sdf_p_19: string): __SdfOutcome<Uint8Array, string> {
    sdfValidateString(__sdf_p_18);
    sdfValidateString(__sdf_p_19);
    const __sdf_return_token = Symbol();
    try {
    const __sdf_local_22 = ((): Uint8Array => {
    const __sdf_match_2 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_368(__sdf_p_18);
})();
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    const __sdf_local_20 = __sdf_bytes_copy((__sdf_match_2).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_20;
})();
}
case 2: {
    const __sdf_local_21 = (__sdf_match_2).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_21;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    const __sdf_local_25 = ((): Uint8Array => {
    const __sdf_match_23 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_368(__sdf_p_19);
})();
switch ((__sdf_match_23).sdf_tag) {
case 1: {
    const __sdf_local_23 = __sdf_bytes_copy((__sdf_match_23).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_23;
})();
}
case 2: {
    const __sdf_local_24 = (__sdf_match_23).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_24;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    return ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 1, sdf_success: __sdf_public_fn_370(((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_379 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_22;
})();
    const __sdf_local_380 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_25;
})();
    void undefined;
    return ([__sdf_local_379, __sdf_local_380] as ReadonlyArray<Uint8Array>);
})())} as __SdfOutcome<Uint8Array, string>);
})();
    } catch (transfer) {
        if (transfer instanceof __SdfFunctionReturn && transfer.token === __sdf_return_token) return transfer.value as __SdfOutcome<Uint8Array, string>;
        throw transfer;
    }
  }
function __sdf_public_fn_344(__sdf_p_26: __sdf_public_type_690, __sdf_p_27: ReadonlyArray<__sdf_public_type_337>): __SdfOutcome<Uint8Array, string> {
    const __sdf_return_token = Symbol();
    try {
    const __sdf_local_30 = ((): __sdf_public_type_340 => {
    const __sdf_match_2 = ((): __SdfOutcome<__sdf_public_type_340, string> => {
    return __sdf_public_fn_377(__sdf_p_26, __sdf_p_27);
})();
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    const __sdf_local_28 = (__sdf_match_2).sdf_success;
    return ((): __sdf_public_type_340 => {
    void undefined;
    return __sdf_local_28;
})();
}
case 2: {
    const __sdf_local_29 = (__sdf_match_2).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_29;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    const __sdf_local_33 = ((): Uint8Array => {
    const __sdf_match_23 = ((): __SdfOutcome<Uint8Array, string> => {
    const __sdf_arg_24_0 = ((): string => {
    void undefined;
    return "  --> ";
})();
    return __sdf_public_fn_343(__sdf_arg_24_0, (__sdf_nominal_unwrap_690((__sdf_nominal_unwrap_340(__sdf_local_30)).__sdf_field_341)).__sdf_field_712);
})();
switch ((__sdf_match_23).sdf_tag) {
case 1: {
    const __sdf_local_31 = __sdf_bytes_copy((__sdf_match_23).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_31;
})();
}
case 2: {
    const __sdf_local_32 = (__sdf_match_23).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_32;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    const __sdf_local_39 = ((): Uint8Array => {
    const __sdf_match_49 = ((): __SdfMaybe<__sdf_public_type_693> => {
    const __sdf_local_382 = ((): __sdf_public_type_690 => {
    const __sdf_local_381 = ((): __sdf_public_type_340 => {
    void undefined;
    return __sdf_local_30;
})();
    void undefined;
    return (__sdf_nominal_unwrap_340(__sdf_local_381)).__sdf_field_341;
})();
    void undefined;
    return __sdf_maybe_copy((__sdf_nominal_unwrap_690(__sdf_local_382)).__sdf_field_715, (__sdf_copy_0: __sdf_public_type_693): __sdf_public_type_693 => {
    return __sdf_copy_0;
});
})();
switch ((__sdf_match_49).sdf_tag) {
case 1: {
    const __sdf_local_34 = (__sdf_match_49).sdf_payload;
    const __sdf_local_35 = ((): __sdf_public_type_691 => {
    void undefined;
    return ((): __sdf_public_type_691 => {
    const __sdf_local_383 = ((): __sdf_public_type_693 => {
    void undefined;
    return __sdf_local_34;
})();
    void undefined;
    return (__sdf_nominal_unwrap_693(__sdf_local_383)).__sdf_field_722;
})();
})();
    return __sdf_public_fn_370(((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_384 = new Uint8Array([((): number => {
    void undefined;
    return 58;
})()]);
    const __sdf_local_385 = ((): Uint8Array => {
    return __sdf_public_fn_371((__sdf_nominal_unwrap_691(__sdf_local_35)).__sdf_field_718);
})();
    const __sdf_local_386 = new Uint8Array([((): number => {
    void undefined;
    return 58;
})()]);
    const __sdf_local_387 = ((): Uint8Array => {
    return __sdf_public_fn_371((__sdf_nominal_unwrap_691(__sdf_local_35)).__sdf_field_719);
})();
    void undefined;
    return ([__sdf_local_384, __sdf_local_385, __sdf_local_386, __sdf_local_387] as ReadonlyArray<Uint8Array>);
})());
}
case 0: {
    const __sdf_local_38 = ((): Uint8Array => {
    const __sdf_match_117 = __sdf_public_fn_368(((): string => {
    void undefined;
    return ":bytes ";
})());
switch ((__sdf_match_117).sdf_tag) {
case 1: {
    const __sdf_local_36 = __sdf_bytes_copy((__sdf_match_117).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_36;
})();
}
case 2: {
    const __sdf_local_37 = (__sdf_match_117).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_37;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    return __sdf_public_fn_370(((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_388 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_38;
})();
    const __sdf_local_389 = ((): Uint8Array => {
    return __sdf_public_fn_371((__sdf_nominal_unwrap_690((__sdf_nominal_unwrap_340(__sdf_local_30)).__sdf_field_341)).__sdf_field_713);
})();
    const __sdf_local_390 = new Uint8Array([((): number => {
    void undefined;
    return 46;
})(), ((): number => {
    void undefined;
    return 46;
})()]);
    const __sdf_local_391 = ((): Uint8Array => {
    return __sdf_public_fn_371((__sdf_nominal_unwrap_690((__sdf_nominal_unwrap_340(__sdf_local_30)).__sdf_field_341)).__sdf_field_714);
})();
    void undefined;
    return ([__sdf_local_388, __sdf_local_389, __sdf_local_390, __sdf_local_391] as ReadonlyArray<Uint8Array>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    const __sdf_local_41 = ((): Uint8Array => {
    const __sdf_match_175 = ((): __SdfMaybe<__sdf_public_type_690> => {
    const __sdf_local_392 = ((): __sdf_public_type_340 => {
    void undefined;
    return __sdf_local_30;
})();
    void undefined;
    return __sdf_maybe_copy((__sdf_nominal_unwrap_340(__sdf_local_392)).__sdf_field_342, (__sdf_copy_0: __sdf_public_type_690): __sdf_public_type_690 => {
    return __sdf_copy_0;
});
})();
switch ((__sdf_match_175).sdf_tag) {
case 1: {
    const __sdf_local_40 = (__sdf_match_175).sdf_payload;
    return __sdf_public_fn_370(((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_394 = new Uint8Array([((): number => {
    void undefined;
    return 10;
})(), ((): number => {
    void undefined;
    return 32;
})(), ((): number => {
    void undefined;
    return 32;
})(), ((): number => {
    void undefined;
    return 124;
})(), ((): number => {
    void undefined;
    return 32;
})()]);
    const __sdf_local_395 = ((): Uint8Array => {
    const __sdf_local_393 = ((): __sdf_public_type_690 => {
    void undefined;
    return __sdf_local_40;
})();
    void undefined;
    return __sdf_bytes_copy((__sdf_nominal_unwrap_690(__sdf_local_393)).__sdf_field_716);
})();
    void undefined;
    return ([__sdf_local_394, __sdf_local_395] as ReadonlyArray<Uint8Array>);
})());
}
case 0: {
    return new Uint8Array([]);
}
}
throw new TypeError("invalid match tag");
})();
    return ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 1, sdf_success: __sdf_public_fn_370(((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_396 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_33;
})();
    const __sdf_local_397 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_39;
})();
    const __sdf_local_398 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_41;
})();
    void undefined;
    return ([__sdf_local_396, __sdf_local_397, __sdf_local_398] as ReadonlyArray<Uint8Array>);
})())} as __SdfOutcome<Uint8Array, string>);
})();
    } catch (transfer) {
        if (transfer instanceof __SdfFunctionReturn && transfer.token === __sdf_return_token) return transfer.value as __SdfOutcome<Uint8Array, string>;
        throw transfer;
    }
  }
function __sdf_public_fn_345(__sdf_p_42: __sdf_public_type_327, __sdf_p_43: ReadonlyArray<__sdf_public_type_337>): __SdfOutcome<Uint8Array, string> {
    const __sdf_return_token = Symbol();
    try {
    const __sdf_local_46 = ((): Uint8Array => {
    const __sdf_match_2 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_368((__sdf_nominal_unwrap_327(__sdf_p_42)).__sdf_field_328);
})();
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    const __sdf_local_44 = __sdf_bytes_copy((__sdf_match_2).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_44;
})();
}
case 2: {
    const __sdf_local_45 = (__sdf_match_2).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_45;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    const __sdf_local_51 = ((): Uint8Array => {
    let __sdf_local_403: Uint8Array = undefined as unknown as Uint8Array;
    {
    const __sdf_scoped_402: __SdfMaybe<string> = (__sdf_nominal_unwrap_327(__sdf_p_42)).__sdf_field_329;
    __sdf_local_403 = ((): Uint8Array => {
    const __sdf_match_29 = __sdf_scoped_402;
switch ((__sdf_match_29).sdf_tag) {
case 1: {
    const __sdf_scoped_47: string = (__sdf_match_29).sdf_payload;
    const __sdf_local_50 = ((): Uint8Array => {
    const __sdf_match_33 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_368(__sdf_scoped_47);
})();
switch ((__sdf_match_33).sdf_tag) {
case 1: {
    const __sdf_local_48 = __sdf_bytes_copy((__sdf_match_33).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_48;
})();
}
case 2: {
    const __sdf_local_49 = (__sdf_match_33).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_49;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    return __sdf_public_fn_370(((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_399 = new Uint8Array([((): number => {
    void undefined;
    return 91;
})()]);
    const __sdf_local_400 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_50;
})();
    const __sdf_local_401 = new Uint8Array([((): number => {
    void undefined;
    return 93;
})()]);
    void undefined;
    return ([__sdf_local_399, __sdf_local_400, __sdf_local_401] as ReadonlyArray<Uint8Array>);
})());
}
case 0: {
    return new Uint8Array([]);
}
}
throw new TypeError("invalid match tag");
})();
    }
    return __sdf_local_403;
})();
    const __sdf_local_54 = ((): Uint8Array => {
    const __sdf_match_86 = ((): __SdfOutcome<Uint8Array, string> => {
    const __sdf_arg_87_0 = ((): string => {
    void undefined;
    return ": ";
})();
    return __sdf_public_fn_343(__sdf_arg_87_0, (__sdf_nominal_unwrap_314((__sdf_nominal_unwrap_327(__sdf_p_42)).__sdf_field_330)).__sdf_field_315);
})();
switch ((__sdf_match_86).sdf_tag) {
case 1: {
    const __sdf_local_52 = __sdf_bytes_copy((__sdf_match_86).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_52;
})();
}
case 2: {
    const __sdf_local_53 = (__sdf_match_86).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_53;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    let __sdf_local_55: Uint8Array = __sdf_public_fn_370(((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_404 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_46;
})();
    const __sdf_local_405 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_51;
})();
    const __sdf_local_406 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_54;
})();
    void undefined;
    return ([__sdf_local_404, __sdf_local_405, __sdf_local_406] as ReadonlyArray<Uint8Array>);
})());
    void ((): undefined => {
    {
    const __sdf_scoped_461: __SdfMaybe<__sdf_public_type_690> = (__sdf_nominal_unwrap_327(__sdf_p_42)).__sdf_field_331;
    void ((): undefined => {
    const __sdf_match_145 = __sdf_scoped_461;
switch ((__sdf_match_145).sdf_tag) {
case 1: {
    const __sdf_scoped_56: __sdf_public_type_690 = (__sdf_match_145).sdf_payload;
    {
    const __sdf_local_59 = ((): Uint8Array => {
    const __sdf_match_151 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_344(__sdf_scoped_56, __sdf_p_43);
})();
switch ((__sdf_match_151).sdf_tag) {
case 1: {
    const __sdf_local_57 = __sdf_bytes_copy((__sdf_match_151).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_57;
})();
}
case 2: {
    const __sdf_local_58 = (__sdf_match_151).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_58;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    void ((): Uint8Array => {
    const __sdf_local_410 = __sdf_public_fn_370(((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_407 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_55;
})();
    const __sdf_local_408 = new Uint8Array([((): number => {
    void undefined;
    return 10;
})()]);
    const __sdf_local_409 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_59;
})();
    void undefined;
    return ([__sdf_local_407, __sdf_local_408, __sdf_local_409] as ReadonlyArray<Uint8Array>);
})());
    void undefined;
    __sdf_local_55 = __sdf_local_410;
    return __sdf_local_55;
})();
    }
    for (const __sdf_each_60 of ((): ReadonlyArray<__sdf_public_type_318> => {
    void undefined;
    return __sdf_seq_copy((__sdf_nominal_unwrap_327(__sdf_p_42)).__sdf_field_332, (__sdf_copy_0: __sdf_public_type_318): __sdf_public_type_318 => {
    return __sdf_copy_0;
});
})()) {
    const __sdf_local_60 = __sdf_each_60;
    const __sdf_local_63 = ((): Uint8Array => {
    const __sdf_match_217 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_344((__sdf_nominal_unwrap_318(__sdf_local_60)).__sdf_field_319, __sdf_p_43);
})();
switch ((__sdf_match_217).sdf_tag) {
case 1: {
    const __sdf_local_61 = __sdf_bytes_copy((__sdf_match_217).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_61;
})();
}
case 2: {
    const __sdf_local_62 = (__sdf_match_217).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_62;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    void ((): Uint8Array => {
    const __sdf_local_415 = __sdf_public_fn_370(((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_412 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_55;
})();
    const __sdf_local_413 = new Uint8Array([((): number => {
    void undefined;
    return 10;
})()]);
    const __sdf_local_414 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_63;
})();
    void undefined;
    return ([__sdf_local_412, __sdf_local_413, __sdf_local_414] as ReadonlyArray<Uint8Array>);
})());
    void undefined;
    __sdf_local_55 = __sdf_local_415;
    return __sdf_local_55;
})();
    void ((): undefined => {
    const __sdf_match_275 = ((): __SdfMaybe<__sdf_public_type_314> => {
    const __sdf_local_416 = ((): __sdf_public_type_318 => {
    void undefined;
    return __sdf_local_60;
})();
    void undefined;
    return __sdf_maybe_copy((__sdf_nominal_unwrap_318(__sdf_local_416)).__sdf_field_320, (__sdf_copy_0: __sdf_public_type_314): __sdf_public_type_314 => {
    return __sdf_copy_0;
});
})();
switch ((__sdf_match_275).sdf_tag) {
case 1: {
    const __sdf_local_64 = (__sdf_match_275).sdf_payload;
    {
    const __sdf_local_67 = ((): Uint8Array => {
    const __sdf_match_292 = ((): __SdfOutcome<Uint8Array, string> => {
    const __sdf_arg_293_0 = ((): string => {
    void undefined;
    return "\u{a}  = ";
})();
    return __sdf_public_fn_343(__sdf_arg_293_0, (__sdf_nominal_unwrap_314(__sdf_local_64)).__sdf_field_315);
})();
switch ((__sdf_match_292).sdf_tag) {
case 1: {
    const __sdf_local_65 = __sdf_bytes_copy((__sdf_match_292).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_65;
})();
}
case 2: {
    const __sdf_local_66 = (__sdf_match_292).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_66;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    void ((): Uint8Array => {
    const __sdf_local_419 = __sdf_public_fn_370(((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_417 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_55;
})();
    const __sdf_local_418 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_67;
})();
    void undefined;
    return ([__sdf_local_417, __sdf_local_418] as ReadonlyArray<Uint8Array>);
})());
    void undefined;
    __sdf_local_55 = __sdf_local_419;
    return __sdf_local_55;
})();
    }
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
case 0: {
    {
    }
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
}
throw new TypeError("invalid match tag");
})();
    }
    for (const __sdf_each_68 of ((): ReadonlyArray<__sdf_public_type_314> => {
    void undefined;
    return __sdf_seq_copy((__sdf_nominal_unwrap_327(__sdf_p_42)).__sdf_field_333, (__sdf_copy_0: __sdf_public_type_314): __sdf_public_type_314 => {
    return __sdf_copy_0;
});
})()) {
    const __sdf_local_68 = __sdf_each_68;
    const __sdf_local_71 = ((): Uint8Array => {
    const __sdf_match_368 = ((): __SdfOutcome<Uint8Array, string> => {
    const __sdf_arg_369_0 = ((): string => {
    void undefined;
    return "\u{a}  = note: ";
})();
    return __sdf_public_fn_343(__sdf_arg_369_0, (__sdf_nominal_unwrap_314(__sdf_local_68)).__sdf_field_315);
})();
switch ((__sdf_match_368).sdf_tag) {
case 1: {
    const __sdf_local_69 = __sdf_bytes_copy((__sdf_match_368).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_69;
})();
}
case 2: {
    const __sdf_local_70 = (__sdf_match_368).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_70;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    void ((): Uint8Array => {
    const __sdf_local_423 = __sdf_public_fn_370(((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_421 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_55;
})();
    const __sdf_local_422 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_71;
})();
    void undefined;
    return ([__sdf_local_421, __sdf_local_422] as ReadonlyArray<Uint8Array>);
})());
    void undefined;
    __sdf_local_55 = __sdf_local_423;
    return __sdf_local_55;
})();
    }
    for (const __sdf_each_72 of ((): ReadonlyArray<__sdf_public_type_324> => {
    void undefined;
    return __sdf_seq_copy((__sdf_nominal_unwrap_327(__sdf_p_42)).__sdf_field_334, (__sdf_copy_0: __sdf_public_type_324): __sdf_public_type_324 => {
    return __sdf_copy_0;
});
})()) {
    const __sdf_local_72 = __sdf_each_72;
    const __sdf_local_75 = ((): Uint8Array => {
    const __sdf_match_431 = ((): __SdfOutcome<Uint8Array, string> => {
    const __sdf_arg_432_0 = ((): string => {
    void undefined;
    return "\u{a}  = help: ";
})();
    return __sdf_public_fn_343(__sdf_arg_432_0, (__sdf_nominal_unwrap_314((__sdf_nominal_unwrap_324(__sdf_local_72)).__sdf_field_325)).__sdf_field_315);
})();
switch ((__sdf_match_431).sdf_tag) {
case 1: {
    const __sdf_local_73 = __sdf_bytes_copy((__sdf_match_431).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_73;
})();
}
case 2: {
    const __sdf_local_74 = (__sdf_match_431).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_74;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    void ((): Uint8Array => {
    const __sdf_local_427 = __sdf_public_fn_370(((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_425 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_55;
})();
    const __sdf_local_426 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_75;
})();
    void undefined;
    return ([__sdf_local_425, __sdf_local_426] as ReadonlyArray<Uint8Array>);
})());
    void undefined;
    __sdf_local_55 = __sdf_local_427;
    return __sdf_local_55;
})();
    for (const __sdf_each_76 of ((): ReadonlyArray<__sdf_public_type_321> => {
    const __sdf_local_428 = ((): __sdf_public_type_324 => {
    void undefined;
    return __sdf_local_72;
})();
    void undefined;
    return __sdf_seq_copy((__sdf_nominal_unwrap_324(__sdf_local_428)).__sdf_field_326, (__sdf_copy_0: __sdf_public_type_321): __sdf_public_type_321 => {
    return __sdf_copy_0;
});
})()) {
    const __sdf_local_76 = __sdf_each_76;
    const __sdf_local_79 = ((): Uint8Array => {
    const __sdf_match_500 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_344((__sdf_nominal_unwrap_321(__sdf_local_76)).__sdf_field_322, __sdf_p_43);
})();
switch ((__sdf_match_500).sdf_tag) {
case 1: {
    const __sdf_local_77 = __sdf_bytes_copy((__sdf_match_500).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_77;
})();
}
case 2: {
    const __sdf_local_78 = (__sdf_match_500).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_78;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    const __sdf_local_82 = ((): Uint8Array => {
    const __sdf_match_521 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_373((__sdf_nominal_unwrap_321(__sdf_local_76)).__sdf_field_323);
})();
switch ((__sdf_match_521).sdf_tag) {
case 1: {
    const __sdf_local_80 = __sdf_bytes_copy((__sdf_match_521).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_80;
})();
}
case 2: {
    const __sdf_local_81 = (__sdf_match_521).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_81;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    const __sdf_local_85 = ((): Uint8Array => {
    const __sdf_match_542 = __sdf_public_fn_368(((): string => {
    void undefined;
    return "\u{a}  = replacement: ";
})());
switch ((__sdf_match_542).sdf_tag) {
case 1: {
    const __sdf_local_83 = __sdf_bytes_copy((__sdf_match_542).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_83;
})();
}
case 2: {
    const __sdf_local_84 = (__sdf_match_542).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_84;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    void ((): Uint8Array => {
    const __sdf_local_435 = __sdf_public_fn_370(((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_430 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_55;
})();
    const __sdf_local_431 = new Uint8Array([((): number => {
    void undefined;
    return 10;
})()]);
    const __sdf_local_432 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_79;
})();
    const __sdf_local_433 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_85;
})();
    const __sdf_local_434 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_82;
})();
    void undefined;
    return ([__sdf_local_430, __sdf_local_431, __sdf_local_432, __sdf_local_433, __sdf_local_434] as ReadonlyArray<Uint8Array>);
})());
    void undefined;
    __sdf_local_55 = __sdf_local_435;
    return __sdf_local_55;
})();
    }
    }
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 1, sdf_success: ((): Uint8Array => {
    void undefined;
    return __sdf_local_55;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
case 0: {
    {
    }
    for (const __sdf_each_86 of ((): ReadonlyArray<__sdf_public_type_318> => {
    void undefined;
    return __sdf_seq_copy((__sdf_nominal_unwrap_327(__sdf_p_42)).__sdf_field_332, (__sdf_copy_0: __sdf_public_type_318): __sdf_public_type_318 => {
    return __sdf_copy_0;
});
})()) {
    const __sdf_local_86 = __sdf_each_86;
    const __sdf_local_89 = ((): Uint8Array => {
    const __sdf_match_641 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_344((__sdf_nominal_unwrap_318(__sdf_local_86)).__sdf_field_319, __sdf_p_43);
})();
switch ((__sdf_match_641).sdf_tag) {
case 1: {
    const __sdf_local_87 = __sdf_bytes_copy((__sdf_match_641).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_87;
})();
}
case 2: {
    const __sdf_local_88 = (__sdf_match_641).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_88;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    void ((): Uint8Array => {
    const __sdf_local_440 = __sdf_public_fn_370(((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_437 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_55;
})();
    const __sdf_local_438 = new Uint8Array([((): number => {
    void undefined;
    return 10;
})()]);
    const __sdf_local_439 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_89;
})();
    void undefined;
    return ([__sdf_local_437, __sdf_local_438, __sdf_local_439] as ReadonlyArray<Uint8Array>);
})());
    void undefined;
    __sdf_local_55 = __sdf_local_440;
    return __sdf_local_55;
})();
    void ((): undefined => {
    const __sdf_match_699 = ((): __SdfMaybe<__sdf_public_type_314> => {
    const __sdf_local_441 = ((): __sdf_public_type_318 => {
    void undefined;
    return __sdf_local_86;
})();
    void undefined;
    return __sdf_maybe_copy((__sdf_nominal_unwrap_318(__sdf_local_441)).__sdf_field_320, (__sdf_copy_0: __sdf_public_type_314): __sdf_public_type_314 => {
    return __sdf_copy_0;
});
})();
switch ((__sdf_match_699).sdf_tag) {
case 1: {
    const __sdf_local_90 = (__sdf_match_699).sdf_payload;
    {
    const __sdf_local_93 = ((): Uint8Array => {
    const __sdf_match_716 = ((): __SdfOutcome<Uint8Array, string> => {
    const __sdf_arg_717_0 = ((): string => {
    void undefined;
    return "\u{a}  = ";
})();
    return __sdf_public_fn_343(__sdf_arg_717_0, (__sdf_nominal_unwrap_314(__sdf_local_90)).__sdf_field_315);
})();
switch ((__sdf_match_716).sdf_tag) {
case 1: {
    const __sdf_local_91 = __sdf_bytes_copy((__sdf_match_716).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_91;
})();
}
case 2: {
    const __sdf_local_92 = (__sdf_match_716).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_92;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    void ((): Uint8Array => {
    const __sdf_local_444 = __sdf_public_fn_370(((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_442 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_55;
})();
    const __sdf_local_443 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_93;
})();
    void undefined;
    return ([__sdf_local_442, __sdf_local_443] as ReadonlyArray<Uint8Array>);
})());
    void undefined;
    __sdf_local_55 = __sdf_local_444;
    return __sdf_local_55;
})();
    }
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
case 0: {
    {
    }
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
}
throw new TypeError("invalid match tag");
})();
    }
    for (const __sdf_each_94 of ((): ReadonlyArray<__sdf_public_type_314> => {
    void undefined;
    return __sdf_seq_copy((__sdf_nominal_unwrap_327(__sdf_p_42)).__sdf_field_333, (__sdf_copy_0: __sdf_public_type_314): __sdf_public_type_314 => {
    return __sdf_copy_0;
});
})()) {
    const __sdf_local_94 = __sdf_each_94;
    const __sdf_local_97 = ((): Uint8Array => {
    const __sdf_match_792 = ((): __SdfOutcome<Uint8Array, string> => {
    const __sdf_arg_793_0 = ((): string => {
    void undefined;
    return "\u{a}  = note: ";
})();
    return __sdf_public_fn_343(__sdf_arg_793_0, (__sdf_nominal_unwrap_314(__sdf_local_94)).__sdf_field_315);
})();
switch ((__sdf_match_792).sdf_tag) {
case 1: {
    const __sdf_local_95 = __sdf_bytes_copy((__sdf_match_792).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_95;
})();
}
case 2: {
    const __sdf_local_96 = (__sdf_match_792).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_96;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    void ((): Uint8Array => {
    const __sdf_local_448 = __sdf_public_fn_370(((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_446 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_55;
})();
    const __sdf_local_447 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_97;
})();
    void undefined;
    return ([__sdf_local_446, __sdf_local_447] as ReadonlyArray<Uint8Array>);
})());
    void undefined;
    __sdf_local_55 = __sdf_local_448;
    return __sdf_local_55;
})();
    }
    for (const __sdf_each_98 of ((): ReadonlyArray<__sdf_public_type_324> => {
    void undefined;
    return __sdf_seq_copy((__sdf_nominal_unwrap_327(__sdf_p_42)).__sdf_field_334, (__sdf_copy_0: __sdf_public_type_324): __sdf_public_type_324 => {
    return __sdf_copy_0;
});
})()) {
    const __sdf_local_98 = __sdf_each_98;
    const __sdf_local_101 = ((): Uint8Array => {
    const __sdf_match_855 = ((): __SdfOutcome<Uint8Array, string> => {
    const __sdf_arg_856_0 = ((): string => {
    void undefined;
    return "\u{a}  = help: ";
})();
    return __sdf_public_fn_343(__sdf_arg_856_0, (__sdf_nominal_unwrap_314((__sdf_nominal_unwrap_324(__sdf_local_98)).__sdf_field_325)).__sdf_field_315);
})();
switch ((__sdf_match_855).sdf_tag) {
case 1: {
    const __sdf_local_99 = __sdf_bytes_copy((__sdf_match_855).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_99;
})();
}
case 2: {
    const __sdf_local_100 = (__sdf_match_855).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_100;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    void ((): Uint8Array => {
    const __sdf_local_452 = __sdf_public_fn_370(((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_450 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_55;
})();
    const __sdf_local_451 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_101;
})();
    void undefined;
    return ([__sdf_local_450, __sdf_local_451] as ReadonlyArray<Uint8Array>);
})());
    void undefined;
    __sdf_local_55 = __sdf_local_452;
    return __sdf_local_55;
})();
    for (const __sdf_each_102 of ((): ReadonlyArray<__sdf_public_type_321> => {
    const __sdf_local_453 = ((): __sdf_public_type_324 => {
    void undefined;
    return __sdf_local_98;
})();
    void undefined;
    return __sdf_seq_copy((__sdf_nominal_unwrap_324(__sdf_local_453)).__sdf_field_326, (__sdf_copy_0: __sdf_public_type_321): __sdf_public_type_321 => {
    return __sdf_copy_0;
});
})()) {
    const __sdf_local_102 = __sdf_each_102;
    const __sdf_local_105 = ((): Uint8Array => {
    const __sdf_match_924 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_344((__sdf_nominal_unwrap_321(__sdf_local_102)).__sdf_field_322, __sdf_p_43);
})();
switch ((__sdf_match_924).sdf_tag) {
case 1: {
    const __sdf_local_103 = __sdf_bytes_copy((__sdf_match_924).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_103;
})();
}
case 2: {
    const __sdf_local_104 = (__sdf_match_924).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_104;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    const __sdf_local_108 = ((): Uint8Array => {
    const __sdf_match_945 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_373((__sdf_nominal_unwrap_321(__sdf_local_102)).__sdf_field_323);
})();
switch ((__sdf_match_945).sdf_tag) {
case 1: {
    const __sdf_local_106 = __sdf_bytes_copy((__sdf_match_945).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_106;
})();
}
case 2: {
    const __sdf_local_107 = (__sdf_match_945).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_107;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    const __sdf_local_111 = ((): Uint8Array => {
    const __sdf_match_966 = __sdf_public_fn_368(((): string => {
    void undefined;
    return "\u{a}  = replacement: ";
})());
switch ((__sdf_match_966).sdf_tag) {
case 1: {
    const __sdf_local_109 = __sdf_bytes_copy((__sdf_match_966).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_109;
})();
}
case 2: {
    const __sdf_local_110 = (__sdf_match_966).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_110;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    void ((): Uint8Array => {
    const __sdf_local_460 = __sdf_public_fn_370(((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_455 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_55;
})();
    const __sdf_local_456 = new Uint8Array([((): number => {
    void undefined;
    return 10;
})()]);
    const __sdf_local_457 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_105;
})();
    const __sdf_local_458 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_111;
})();
    const __sdf_local_459 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_108;
})();
    void undefined;
    return ([__sdf_local_455, __sdf_local_456, __sdf_local_457, __sdf_local_458, __sdf_local_459] as ReadonlyArray<Uint8Array>);
})());
    void undefined;
    __sdf_local_55 = __sdf_local_460;
    return __sdf_local_55;
})();
    }
    }
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 1, sdf_success: ((): Uint8Array => {
    void undefined;
    return __sdf_local_55;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    throw new Error("unreachable transfer");
    }
})();
    throw new Error("unreachable transfer");
    } catch (transfer) {
        if (transfer instanceof __SdfFunctionReturn && transfer.token === __sdf_return_token) return transfer.value as __SdfOutcome<Uint8Array, string>;
        throw transfer;
    }
  }
function __sdf_public_fn_346(__sdf_p_112: __sdf_public_type_335, __sdf_p_113: ReadonlyArray<__sdf_public_type_337>): __SdfOutcome<Uint8Array, string> {
    const __sdf_return_token = Symbol();
    try {
    let __sdf_local_114: Uint8Array = new Uint8Array([]);
    let __sdf_local_115: boolean = ((): boolean => {
    void undefined;
    return true;
})();
    for (const __sdf_each_116 of ((): ReadonlyArray<__sdf_public_type_327> => {
    void undefined;
    return __sdf_seq_copy((__sdf_nominal_unwrap_335(__sdf_p_112)).__sdf_field_336, (__sdf_copy_0: __sdf_public_type_327): __sdf_public_type_327 => {
    return __sdf_copy_0;
});
})()) {
    const __sdf_local_116 = __sdf_each_116;
    const __sdf_local_119 = ((): Uint8Array => {
    const __sdf_match_18 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_345(__sdf_local_116, __sdf_p_113);
})();
switch ((__sdf_match_18).sdf_tag) {
case 1: {
    const __sdf_local_117 = __sdf_bytes_copy((__sdf_match_18).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_117;
})();
}
case 2: {
    const __sdf_local_118 = (__sdf_match_18).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_118;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    void ((): Uint8Array => {
    const __sdf_local_466 = __sdf_public_fn_370(((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_463 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_114;
})();
    const __sdf_local_464 = ((): Uint8Array => {
    void undefined;
    return ((): Uint8Array => {
if (((): boolean => {
    void undefined;
    return __sdf_local_115;
})()) {
    return new Uint8Array([]);
} else {
    return new Uint8Array([((): number => {
    void undefined;
    return 10;
})()]);
}
})();
})();
    const __sdf_local_465 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_119;
})();
    void undefined;
    return ([__sdf_local_463, __sdf_local_464, __sdf_local_465] as ReadonlyArray<Uint8Array>);
})());
    void undefined;
    __sdf_local_114 = __sdf_local_466;
    return __sdf_local_114;
})();
    void ((): boolean => {
    const __sdf_local_467 = ((): boolean => {
    void undefined;
    return false;
})();
    void undefined;
    __sdf_local_115 = __sdf_local_467;
    return __sdf_local_115;
})();
    }
    return ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 1, sdf_success: ((): Uint8Array => {
    void undefined;
    return __sdf_local_114;
})()} as __SdfOutcome<Uint8Array, string>);
})();
    } catch (transfer) {
        if (transfer instanceof __SdfFunctionReturn && transfer.token === __sdf_return_token) return transfer.value as __SdfOutcome<Uint8Array, string>;
        throw transfer;
    }
  }
function __sdf_public_fn_347(): Uint8Array {
    return new Uint8Array([((): number => {
    void undefined;
    return 110;
})(), ((): number => {
    void undefined;
    return 117;
})(), ((): number => {
    void undefined;
    return 108;
})(), ((): number => {
    void undefined;
    return 108;
})()]);
  }
function __sdf_public_fn_348(__sdf_p_120: ReadonlyArray<Uint8Array>): Uint8Array {
    let __sdf_local_121: Uint8Array = new Uint8Array([((): number => {
    void undefined;
    return 91;
})()]);
    let __sdf_local_122: boolean = ((): boolean => {
    void undefined;
    return true;
})();
    for (const __sdf_each_123 of ((): ReadonlyArray<Uint8Array> => {
    void undefined;
    return __sdf_seq_copy(__sdf_p_120, (__sdf_copy_0: Uint8Array): Uint8Array => {
    return __sdf_bytes_copy(__sdf_copy_0);
});
})()) {
    const __sdf_local_123 = __sdf_bytes_copy(__sdf_each_123);
    void ((): Uint8Array => {
    const __sdf_local_472 = __sdf_public_fn_370(((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_469 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_121;
})();
    const __sdf_local_470 = ((): Uint8Array => {
    void undefined;
    return ((): Uint8Array => {
if (((): boolean => {
    void undefined;
    return __sdf_local_122;
})()) {
    return new Uint8Array([]);
} else {
    return new Uint8Array([((): number => {
    void undefined;
    return 44;
})()]);
}
})();
})();
    const __sdf_local_471 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_123;
})();
    void undefined;
    return ([__sdf_local_469, __sdf_local_470, __sdf_local_471] as ReadonlyArray<Uint8Array>);
})());
    void undefined;
    __sdf_local_121 = __sdf_local_472;
    return __sdf_local_121;
})();
    void ((): boolean => {
    const __sdf_local_473 = ((): boolean => {
    void undefined;
    return false;
})();
    void undefined;
    __sdf_local_122 = __sdf_local_473;
    return __sdf_local_122;
})();
    }
    return __sdf_public_fn_370(((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_474 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_121;
})();
    const __sdf_local_475 = new Uint8Array([((): number => {
    void undefined;
    return 93;
})()]);
    void undefined;
    return ([__sdf_local_474, __sdf_local_475] as ReadonlyArray<Uint8Array>);
})());
  }
function __sdf_public_fn_349(__sdf_p_124: ReadonlyArray<string>, __sdf_p_125: ReadonlyArray<Uint8Array>): __SdfOutcome<Uint8Array, string> {
    const __sdf_return_token = Symbol();
    try {
    let __sdf_local_126: Uint8Array = new Uint8Array([((): number => {
    void undefined;
    return 123;
})()]);
    {
    let __sdf_local_127 = ((): bigint => {
    void undefined;
    return 0n;
})();
    while (((): boolean => {
    const __sdf_local_477 = ((): bigint => {
    void undefined;
    return __sdf_local_127;
})();
    const __sdf_local_478 = ((): bigint => {
    void undefined;
    return __sdf_seq_len(__sdf_p_124);
})();
    void undefined;
    return (__sdf_local_477 < __sdf_local_478);
})()) {
    const __sdf_local_130 = ((): Uint8Array => {
    const __sdf_match_36 = ((): __SdfOutcome<Uint8Array, string> => {
    const __sdf_arg_37_0_0 = __sdf_u64(BigInt(((): bigint => {
    void undefined;
    return __sdf_local_127;
})()));
    void __sdf_seq_read(__sdf_p_124, __sdf_arg_37_0_0);
    return __sdf_public_fn_373(__sdf_seq_read(__sdf_p_124, __sdf_arg_37_0_0));
})();
switch ((__sdf_match_36).sdf_tag) {
case 1: {
    const __sdf_local_128 = __sdf_bytes_copy((__sdf_match_36).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_128;
})();
}
case 2: {
    const __sdf_local_129 = (__sdf_match_36).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_129;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    void ((): Uint8Array => {
    const __sdf_local_488 = __sdf_public_fn_370(((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_483 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_126;
})();
    const __sdf_local_484 = ((): Uint8Array => {
    void undefined;
    return ((): Uint8Array => {
if (((): boolean => {
    const __sdf_local_479 = ((): bigint => {
    void undefined;
    return __sdf_local_127;
})();
    const __sdf_local_480 = __sdf_u64(BigInt(((): number => {
    void undefined;
    return 0;
})()));
    void undefined;
    return (__sdf_local_479 === __sdf_local_480);
})()) {
    return new Uint8Array([]);
} else {
    return new Uint8Array([((): number => {
    void undefined;
    return 44;
})()]);
}
})();
})();
    const __sdf_local_485 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_130;
})();
    const __sdf_local_486 = new Uint8Array([((): number => {
    void undefined;
    return 58;
})()]);
    const __sdf_local_487 = ((): Uint8Array => {
    const __sdf_local_481 = ((): ReadonlyArray<Uint8Array> => {
    void undefined;
    return __sdf_seq_copy(__sdf_p_125, (__sdf_copy_0: Uint8Array): Uint8Array => {
    return __sdf_bytes_copy(__sdf_copy_0);
});
})();
    const __sdf_local_482 = ((): bigint => {
    void undefined;
    return __sdf_local_127;
})();
    void undefined;
    return __sdf_bytes_copy(__sdf_seq_read(__sdf_local_481, __sdf_local_482));
})();
    void undefined;
    return ([__sdf_local_483, __sdf_local_484, __sdf_local_485, __sdf_local_486, __sdf_local_487] as ReadonlyArray<Uint8Array>);
})());
    void undefined;
    __sdf_local_126 = __sdf_local_488;
    return __sdf_local_126;
})();
    __sdf_local_127 = __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_127), BigInt(1n), "+", 0n));
    }
    }
    return ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 1, sdf_success: __sdf_public_fn_370(((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_489 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_126;
})();
    const __sdf_local_490 = new Uint8Array([((): number => {
    void undefined;
    return 125;
})()]);
    void undefined;
    return ([__sdf_local_489, __sdf_local_490] as ReadonlyArray<Uint8Array>);
})())} as __SdfOutcome<Uint8Array, string>);
})();
    } catch (transfer) {
        if (transfer instanceof __SdfFunctionReturn && transfer.token === __sdf_return_token) return transfer.value as __SdfOutcome<Uint8Array, string>;
        throw transfer;
    }
  }
function __sdf_public_fn_350(__sdf_p_131: __sdf_public_type_691): __SdfOutcome<Uint8Array, string> {
    return __sdf_public_fn_349(((): ReadonlyArray<string> => {
    const __sdf_local_491 = ((): string => {
    void undefined;
    return "offset";
})();
    const __sdf_local_492 = ((): string => {
    void undefined;
    return "line";
})();
    const __sdf_local_493 = ((): string => {
    void undefined;
    return "column";
})();
    void undefined;
    return ([__sdf_local_491, __sdf_local_492, __sdf_local_493] as ReadonlyArray<string>);
})(), ((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_494 = ((): Uint8Array => {
    return __sdf_public_fn_371((__sdf_nominal_unwrap_691(__sdf_p_131)).__sdf_field_717);
})();
    const __sdf_local_495 = ((): Uint8Array => {
    return __sdf_public_fn_371((__sdf_nominal_unwrap_691(__sdf_p_131)).__sdf_field_718);
})();
    const __sdf_local_496 = ((): Uint8Array => {
    return __sdf_public_fn_371((__sdf_nominal_unwrap_691(__sdf_p_131)).__sdf_field_719);
})();
    void undefined;
    return ([__sdf_local_494, __sdf_local_495, __sdf_local_496] as ReadonlyArray<Uint8Array>);
})());
  }
function __sdf_public_fn_351(__sdf_p_132: __sdf_public_type_693): __SdfOutcome<Uint8Array, string> {
    const __sdf_return_token = Symbol();
    try {
    const __sdf_local_135 = ((): Uint8Array => {
    const __sdf_match_2 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_350((__sdf_nominal_unwrap_693(__sdf_p_132)).__sdf_field_722);
})();
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    const __sdf_local_133 = __sdf_bytes_copy((__sdf_match_2).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_133;
})();
}
case 2: {
    const __sdf_local_134 = (__sdf_match_2).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_134;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    const __sdf_local_138 = ((): Uint8Array => {
    const __sdf_match_23 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_350((__sdf_nominal_unwrap_693(__sdf_p_132)).__sdf_field_723);
})();
switch ((__sdf_match_23).sdf_tag) {
case 1: {
    const __sdf_local_136 = __sdf_bytes_copy((__sdf_match_23).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_136;
})();
}
case 2: {
    const __sdf_local_137 = (__sdf_match_23).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_137;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    return __sdf_public_fn_349(((): ReadonlyArray<string> => {
    const __sdf_local_497 = ((): string => {
    void undefined;
    return "start";
})();
    const __sdf_local_498 = ((): string => {
    void undefined;
    return "end";
})();
    void undefined;
    return ([__sdf_local_497, __sdf_local_498] as ReadonlyArray<string>);
})(), ((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_499 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_135;
})();
    const __sdf_local_500 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_138;
})();
    void undefined;
    return ([__sdf_local_499, __sdf_local_500] as ReadonlyArray<Uint8Array>);
})());
    } catch (transfer) {
        if (transfer instanceof __SdfFunctionReturn && transfer.token === __sdf_return_token) return transfer.value as __SdfOutcome<Uint8Array, string>;
        throw transfer;
    }
  }
function __sdf_public_fn_352(__sdf_p_139: __sdf_public_type_690, __sdf_p_140: ReadonlyArray<__sdf_public_type_337>): __SdfOutcome<Uint8Array, string> {
    const __sdf_return_token = Symbol();
    try {
    const __sdf_local_143 = ((): __sdf_public_type_340 => {
    const __sdf_match_2 = ((): __SdfOutcome<__sdf_public_type_340, string> => {
    return __sdf_public_fn_377(__sdf_p_139, __sdf_p_140);
})();
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    const __sdf_local_141 = (__sdf_match_2).sdf_success;
    return ((): __sdf_public_type_340 => {
    void undefined;
    return __sdf_local_141;
})();
}
case 2: {
    const __sdf_local_142 = (__sdf_match_2).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_142;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    const __sdf_local_146 = ((): Uint8Array => {
    const __sdf_match_23 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_373((__sdf_nominal_unwrap_690((__sdf_nominal_unwrap_340(__sdf_local_143)).__sdf_field_341)).__sdf_field_712);
})();
switch ((__sdf_match_23).sdf_tag) {
case 1: {
    const __sdf_local_144 = __sdf_bytes_copy((__sdf_match_23).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_144;
})();
}
case 2: {
    const __sdf_local_145 = (__sdf_match_23).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_145;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    const __sdf_local_150 = ((): Uint8Array => {
    const __sdf_match_44 = ((): __SdfMaybe<__sdf_public_type_693> => {
    const __sdf_local_502 = ((): __sdf_public_type_690 => {
    const __sdf_local_501 = ((): __sdf_public_type_340 => {
    void undefined;
    return __sdf_local_143;
})();
    void undefined;
    return (__sdf_nominal_unwrap_340(__sdf_local_501)).__sdf_field_341;
})();
    void undefined;
    return __sdf_maybe_copy((__sdf_nominal_unwrap_690(__sdf_local_502)).__sdf_field_715, (__sdf_copy_0: __sdf_public_type_693): __sdf_public_type_693 => {
    return __sdf_copy_0;
});
})();
switch ((__sdf_match_44).sdf_tag) {
case 1: {
    const __sdf_local_147 = (__sdf_match_44).sdf_payload;
    return ((): Uint8Array => {
    const __sdf_match_65 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_351(__sdf_local_147);
})();
switch ((__sdf_match_65).sdf_tag) {
case 1: {
    const __sdf_local_148 = __sdf_bytes_copy((__sdf_match_65).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_148;
})();
}
case 2: {
    const __sdf_local_149 = (__sdf_match_65).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_149;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
}
case 0: {
    return ((): Uint8Array => {
    void undefined;
    return __sdf_public_fn_347();
})();
}
}
throw new TypeError("invalid match tag");
})();
    const __sdf_local_157 = ((): Uint8Array => {
    const __sdf_match_92 = ((): __SdfMaybe<__sdf_public_type_690> => {
    const __sdf_local_503 = ((): __sdf_public_type_340 => {
    void undefined;
    return __sdf_local_143;
})();
    void undefined;
    return __sdf_maybe_copy((__sdf_nominal_unwrap_340(__sdf_local_503)).__sdf_field_342, (__sdf_copy_0: __sdf_public_type_690): __sdf_public_type_690 => {
    return __sdf_copy_0;
});
})();
switch ((__sdf_match_92).sdf_tag) {
case 1: {
    const __sdf_local_151 = (__sdf_match_92).sdf_payload;
    const __sdf_local_154 = ((): string => {
    const __sdf_match_107 = ((): __SdfOutcome<string, string> => {
    return __sdf_public_fn_369((__sdf_nominal_unwrap_690(__sdf_local_151)).__sdf_field_716);
})();
switch ((__sdf_match_107).sdf_tag) {
case 1: {
    const __sdf_local_152 = (__sdf_match_107).sdf_success;
    return ((): string => {
    void undefined;
    return __sdf_local_152;
})();
}
case 2: {
    const __sdf_local_153 = (__sdf_match_107).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_153;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    return ((): Uint8Array => {
    const __sdf_match_127 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_373(__sdf_local_154);
})();
switch ((__sdf_match_127).sdf_tag) {
case 1: {
    const __sdf_local_155 = __sdf_bytes_copy((__sdf_match_127).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_155;
})();
}
case 2: {
    const __sdf_local_156 = (__sdf_match_127).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_156;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
}
case 0: {
    return ((): Uint8Array => {
    void undefined;
    return __sdf_public_fn_347();
})();
}
}
throw new TypeError("invalid match tag");
})();
    return __sdf_public_fn_349(((): ReadonlyArray<string> => {
    const __sdf_local_504 = ((): string => {
    void undefined;
    return "source";
})();
    const __sdf_local_505 = ((): string => {
    void undefined;
    return "start";
})();
    const __sdf_local_506 = ((): string => {
    void undefined;
    return "end";
})();
    const __sdf_local_507 = ((): string => {
    void undefined;
    return "text";
})();
    const __sdf_local_508 = ((): string => {
    void undefined;
    return "source_line";
})();
    void undefined;
    return ([__sdf_local_504, __sdf_local_505, __sdf_local_506, __sdf_local_507, __sdf_local_508] as ReadonlyArray<string>);
})(), ((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_509 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_146;
})();
    const __sdf_local_510 = ((): Uint8Array => {
    return __sdf_public_fn_371((__sdf_nominal_unwrap_690((__sdf_nominal_unwrap_340(__sdf_local_143)).__sdf_field_341)).__sdf_field_713);
})();
    const __sdf_local_511 = ((): Uint8Array => {
    return __sdf_public_fn_371((__sdf_nominal_unwrap_690((__sdf_nominal_unwrap_340(__sdf_local_143)).__sdf_field_341)).__sdf_field_714);
})();
    const __sdf_local_512 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_150;
})();
    const __sdf_local_513 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_157;
})();
    void undefined;
    return ([__sdf_local_509, __sdf_local_510, __sdf_local_511, __sdf_local_512, __sdf_local_513] as ReadonlyArray<Uint8Array>);
})());
    } catch (transfer) {
        if (transfer instanceof __SdfFunctionReturn && transfer.token === __sdf_return_token) return transfer.value as __SdfOutcome<Uint8Array, string>;
        throw transfer;
    }
  }
function __sdf_public_fn_353(__sdf_p_158: __sdf_public_type_311): __SdfOutcome<Uint8Array, string> {
    const __sdf_return_token = Symbol();
    try {
    const __sdf_local_161 = ((): Uint8Array => {
    const __sdf_match_2 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_373((__sdf_nominal_unwrap_311(__sdf_p_158)).__sdf_field_312);
})();
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    const __sdf_local_159 = __sdf_bytes_copy((__sdf_match_2).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_159;
})();
}
case 2: {
    const __sdf_local_160 = (__sdf_match_2).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_160;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    const __sdf_local_164 = ((): Uint8Array => {
    const __sdf_match_23 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_373((__sdf_nominal_unwrap_311(__sdf_p_158)).__sdf_field_313);
})();
switch ((__sdf_match_23).sdf_tag) {
case 1: {
    const __sdf_local_162 = __sdf_bytes_copy((__sdf_match_23).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_162;
})();
}
case 2: {
    const __sdf_local_163 = (__sdf_match_23).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_163;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    return __sdf_public_fn_349(((): ReadonlyArray<string> => {
    const __sdf_local_514 = ((): string => {
    void undefined;
    return "name";
})();
    const __sdf_local_515 = ((): string => {
    void undefined;
    return "value";
})();
    void undefined;
    return ([__sdf_local_514, __sdf_local_515] as ReadonlyArray<string>);
})(), ((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_516 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_161;
})();
    const __sdf_local_517 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_164;
})();
    void undefined;
    return ([__sdf_local_516, __sdf_local_517] as ReadonlyArray<Uint8Array>);
})());
    } catch (transfer) {
        if (transfer instanceof __SdfFunctionReturn && transfer.token === __sdf_return_token) return transfer.value as __SdfOutcome<Uint8Array, string>;
        throw transfer;
    }
  }
function __sdf_public_fn_354(__sdf_p_165: __sdf_public_type_314): __SdfOutcome<Uint8Array, string> {
    const __sdf_return_token = Symbol();
    try {
    const __sdf_local_168 = ((): Uint8Array => {
    const __sdf_match_2 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_373((__sdf_nominal_unwrap_314(__sdf_p_165)).__sdf_field_315);
})();
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    const __sdf_local_166 = __sdf_bytes_copy((__sdf_match_2).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_166;
})();
}
case 2: {
    const __sdf_local_167 = (__sdf_match_2).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_167;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    const __sdf_local_172 = ((): Uint8Array => {
    let __sdf_local_519: Uint8Array = undefined as unknown as Uint8Array;
    {
    const __sdf_scoped_518: __SdfMaybe<string> = (__sdf_nominal_unwrap_314(__sdf_p_165)).__sdf_field_316;
    __sdf_local_519 = ((): Uint8Array => {
    const __sdf_match_29 = __sdf_scoped_518;
switch ((__sdf_match_29).sdf_tag) {
case 1: {
    const __sdf_scoped_169: string = (__sdf_match_29).sdf_payload;
    return ((): Uint8Array => {
    const __sdf_match_32 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_373(__sdf_scoped_169);
})();
switch ((__sdf_match_32).sdf_tag) {
case 1: {
    const __sdf_local_170 = __sdf_bytes_copy((__sdf_match_32).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_170;
})();
}
case 2: {
    const __sdf_local_171 = (__sdf_match_32).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_171;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
}
case 0: {
    return ((): Uint8Array => {
    void undefined;
    return __sdf_public_fn_347();
})();
}
}
throw new TypeError("invalid match tag");
})();
    }
    return __sdf_local_519;
})();
    const __sdf_local_176 = ((): ReadonlyArray<Uint8Array> => {
    void undefined;
    return __sdf_seq_generate(((): bigint => {
    const __sdf_local_520 = ((): ReadonlyArray<__sdf_public_type_311> => {
    void undefined;
    return __sdf_seq_copy((__sdf_nominal_unwrap_314(__sdf_p_165)).__sdf_field_317, (__sdf_copy_0: __sdf_public_type_311): __sdf_public_type_311 => {
    return __sdf_copy_0;
});
})();
    void undefined;
    return __sdf_seq_len(__sdf_local_520);
})(), (__sdf_local_173: bigint): Uint8Array => {
    return ((): Uint8Array => {
    const __sdf_match_79 = ((): __SdfOutcome<Uint8Array, string> => {
    const __sdf_arg_80_0_0 = __sdf_u64(BigInt(((): bigint => {
    void undefined;
    return __sdf_local_173;
})()));
    void __sdf_seq_read((__sdf_nominal_unwrap_314(__sdf_p_165)).__sdf_field_317, __sdf_arg_80_0_0);
    return __sdf_public_fn_353(__sdf_seq_read((__sdf_nominal_unwrap_314(__sdf_p_165)).__sdf_field_317, __sdf_arg_80_0_0));
})();
switch ((__sdf_match_79).sdf_tag) {
case 1: {
    const __sdf_local_174 = __sdf_bytes_copy((__sdf_match_79).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_174;
})();
}
case 2: {
    const __sdf_local_175 = (__sdf_match_79).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_175;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
});
})();
    return __sdf_public_fn_349(((): ReadonlyArray<string> => {
    const __sdf_local_521 = ((): string => {
    void undefined;
    return "fallback";
})();
    const __sdf_local_522 = ((): string => {
    void undefined;
    return "key";
})();
    const __sdf_local_523 = ((): string => {
    void undefined;
    return "arguments";
})();
    void undefined;
    return ([__sdf_local_521, __sdf_local_522, __sdf_local_523] as ReadonlyArray<string>);
})(), ((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_524 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_168;
})();
    const __sdf_local_525 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_172;
})();
    const __sdf_local_526 = ((): Uint8Array => {
    return __sdf_public_fn_348(__sdf_local_176);
})();
    void undefined;
    return ([__sdf_local_524, __sdf_local_525, __sdf_local_526] as ReadonlyArray<Uint8Array>);
})());
    } catch (transfer) {
        if (transfer instanceof __SdfFunctionReturn && transfer.token === __sdf_return_token) return transfer.value as __SdfOutcome<Uint8Array, string>;
        throw transfer;
    }
  }
function __sdf_public_fn_355(__sdf_p_177: __sdf_public_type_318, __sdf_p_178: ReadonlyArray<__sdf_public_type_337>): __SdfOutcome<Uint8Array, string> {
    const __sdf_return_token = Symbol();
    try {
    const __sdf_local_181 = ((): Uint8Array => {
    const __sdf_match_2 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_352((__sdf_nominal_unwrap_318(__sdf_p_177)).__sdf_field_319, __sdf_p_178);
})();
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    const __sdf_local_179 = __sdf_bytes_copy((__sdf_match_2).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_179;
})();
}
case 2: {
    const __sdf_local_180 = (__sdf_match_2).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_180;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    const __sdf_local_185 = ((): Uint8Array => {
    let __sdf_local_528: Uint8Array = undefined as unknown as Uint8Array;
    {
    const __sdf_scoped_527: __SdfMaybe<__sdf_public_type_314> = (__sdf_nominal_unwrap_318(__sdf_p_177)).__sdf_field_320;
    __sdf_local_528 = ((): Uint8Array => {
    const __sdf_match_29 = __sdf_scoped_527;
switch ((__sdf_match_29).sdf_tag) {
case 1: {
    const __sdf_scoped_182: __sdf_public_type_314 = (__sdf_match_29).sdf_payload;
    return ((): Uint8Array => {
    const __sdf_match_32 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_354(__sdf_scoped_182);
})();
switch ((__sdf_match_32).sdf_tag) {
case 1: {
    const __sdf_local_183 = __sdf_bytes_copy((__sdf_match_32).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_183;
})();
}
case 2: {
    const __sdf_local_184 = (__sdf_match_32).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_184;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
}
case 0: {
    return ((): Uint8Array => {
    void undefined;
    return __sdf_public_fn_347();
})();
}
}
throw new TypeError("invalid match tag");
})();
    }
    return __sdf_local_528;
})();
    return __sdf_public_fn_349(((): ReadonlyArray<string> => {
    const __sdf_local_529 = ((): string => {
    void undefined;
    return "location";
})();
    const __sdf_local_530 = ((): string => {
    void undefined;
    return "message";
})();
    void undefined;
    return ([__sdf_local_529, __sdf_local_530] as ReadonlyArray<string>);
})(), ((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_531 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_181;
})();
    const __sdf_local_532 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_185;
})();
    void undefined;
    return ([__sdf_local_531, __sdf_local_532] as ReadonlyArray<Uint8Array>);
})());
    } catch (transfer) {
        if (transfer instanceof __SdfFunctionReturn && transfer.token === __sdf_return_token) return transfer.value as __SdfOutcome<Uint8Array, string>;
        throw transfer;
    }
  }
function __sdf_public_fn_356(__sdf_p_186: __sdf_public_type_321, __sdf_p_187: ReadonlyArray<__sdf_public_type_337>): __SdfOutcome<Uint8Array, string> {
    const __sdf_return_token = Symbol();
    try {
    const __sdf_local_190 = ((): Uint8Array => {
    const __sdf_match_2 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_352((__sdf_nominal_unwrap_321(__sdf_p_186)).__sdf_field_322, __sdf_p_187);
})();
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    const __sdf_local_188 = __sdf_bytes_copy((__sdf_match_2).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_188;
})();
}
case 2: {
    const __sdf_local_189 = (__sdf_match_2).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_189;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    const __sdf_local_193 = ((): Uint8Array => {
    const __sdf_match_23 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_373((__sdf_nominal_unwrap_321(__sdf_p_186)).__sdf_field_323);
})();
switch ((__sdf_match_23).sdf_tag) {
case 1: {
    const __sdf_local_191 = __sdf_bytes_copy((__sdf_match_23).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_191;
})();
}
case 2: {
    const __sdf_local_192 = (__sdf_match_23).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_192;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    return __sdf_public_fn_349(((): ReadonlyArray<string> => {
    const __sdf_local_533 = ((): string => {
    void undefined;
    return "location";
})();
    const __sdf_local_534 = ((): string => {
    void undefined;
    return "replacement";
})();
    void undefined;
    return ([__sdf_local_533, __sdf_local_534] as ReadonlyArray<string>);
})(), ((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_535 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_190;
})();
    const __sdf_local_536 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_193;
})();
    void undefined;
    return ([__sdf_local_535, __sdf_local_536] as ReadonlyArray<Uint8Array>);
})());
    } catch (transfer) {
        if (transfer instanceof __SdfFunctionReturn && transfer.token === __sdf_return_token) return transfer.value as __SdfOutcome<Uint8Array, string>;
        throw transfer;
    }
  }
function __sdf_public_fn_357(__sdf_p_194: __sdf_public_type_324, __sdf_p_195: ReadonlyArray<__sdf_public_type_337>): __SdfOutcome<Uint8Array, string> {
    const __sdf_return_token = Symbol();
    try {
    const __sdf_local_198 = ((): Uint8Array => {
    const __sdf_match_2 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_354((__sdf_nominal_unwrap_324(__sdf_p_194)).__sdf_field_325);
})();
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    const __sdf_local_196 = __sdf_bytes_copy((__sdf_match_2).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_196;
})();
}
case 2: {
    const __sdf_local_197 = (__sdf_match_2).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_197;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    const __sdf_local_202 = ((): ReadonlyArray<Uint8Array> => {
    void undefined;
    return __sdf_seq_generate(((): bigint => {
    const __sdf_local_537 = ((): ReadonlyArray<__sdf_public_type_321> => {
    void undefined;
    return __sdf_seq_copy((__sdf_nominal_unwrap_324(__sdf_p_194)).__sdf_field_326, (__sdf_copy_0: __sdf_public_type_321): __sdf_public_type_321 => {
    return __sdf_copy_0;
});
})();
    void undefined;
    return __sdf_seq_len(__sdf_local_537);
})(), (__sdf_local_199: bigint): Uint8Array => {
    return ((): Uint8Array => {
    const __sdf_match_42 = ((): __SdfOutcome<Uint8Array, string> => {
    const __sdf_arg_43_0_0 = __sdf_u64(BigInt(((): bigint => {
    void undefined;
    return __sdf_local_199;
})()));
    void __sdf_seq_read((__sdf_nominal_unwrap_324(__sdf_p_194)).__sdf_field_326, __sdf_arg_43_0_0);
    return __sdf_public_fn_356(__sdf_seq_read((__sdf_nominal_unwrap_324(__sdf_p_194)).__sdf_field_326, __sdf_arg_43_0_0), __sdf_p_195);
})();
switch ((__sdf_match_42).sdf_tag) {
case 1: {
    const __sdf_local_200 = __sdf_bytes_copy((__sdf_match_42).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_200;
})();
}
case 2: {
    const __sdf_local_201 = (__sdf_match_42).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_201;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
});
})();
    return __sdf_public_fn_349(((): ReadonlyArray<string> => {
    const __sdf_local_538 = ((): string => {
    void undefined;
    return "message";
})();
    const __sdf_local_539 = ((): string => {
    void undefined;
    return "edits";
})();
    void undefined;
    return ([__sdf_local_538, __sdf_local_539] as ReadonlyArray<string>);
})(), ((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_540 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_198;
})();
    const __sdf_local_541 = ((): Uint8Array => {
    return __sdf_public_fn_348(__sdf_local_202);
})();
    void undefined;
    return ([__sdf_local_540, __sdf_local_541] as ReadonlyArray<Uint8Array>);
})());
    } catch (transfer) {
        if (transfer instanceof __SdfFunctionReturn && transfer.token === __sdf_return_token) return transfer.value as __SdfOutcome<Uint8Array, string>;
        throw transfer;
    }
  }
function __sdf_public_fn_358(__sdf_p_203: __sdf_public_type_327, __sdf_p_204: ReadonlyArray<__sdf_public_type_337>): __SdfOutcome<Uint8Array, string> {
    const __sdf_return_token = Symbol();
    try {
    const __sdf_local_207 = ((): Uint8Array => {
    const __sdf_match_2 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_373((__sdf_nominal_unwrap_327(__sdf_p_203)).__sdf_field_328);
})();
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    const __sdf_local_205 = __sdf_bytes_copy((__sdf_match_2).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_205;
})();
}
case 2: {
    const __sdf_local_206 = (__sdf_match_2).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_206;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    const __sdf_local_211 = ((): Uint8Array => {
    let __sdf_local_543: Uint8Array = undefined as unknown as Uint8Array;
    {
    const __sdf_scoped_542: __SdfMaybe<string> = (__sdf_nominal_unwrap_327(__sdf_p_203)).__sdf_field_329;
    __sdf_local_543 = ((): Uint8Array => {
    const __sdf_match_29 = __sdf_scoped_542;
switch ((__sdf_match_29).sdf_tag) {
case 1: {
    const __sdf_scoped_208: string = (__sdf_match_29).sdf_payload;
    return ((): Uint8Array => {
    const __sdf_match_32 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_373(__sdf_scoped_208);
})();
switch ((__sdf_match_32).sdf_tag) {
case 1: {
    const __sdf_local_209 = __sdf_bytes_copy((__sdf_match_32).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_209;
})();
}
case 2: {
    const __sdf_local_210 = (__sdf_match_32).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_210;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
}
case 0: {
    return ((): Uint8Array => {
    void undefined;
    return __sdf_public_fn_347();
})();
}
}
throw new TypeError("invalid match tag");
})();
    }
    return __sdf_local_543;
})();
    const __sdf_local_214 = ((): Uint8Array => {
    const __sdf_match_60 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_354((__sdf_nominal_unwrap_327(__sdf_p_203)).__sdf_field_330);
})();
switch ((__sdf_match_60).sdf_tag) {
case 1: {
    const __sdf_local_212 = __sdf_bytes_copy((__sdf_match_60).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_212;
})();
}
case 2: {
    const __sdf_local_213 = (__sdf_match_60).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_213;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    const __sdf_local_218 = ((): Uint8Array => {
    let __sdf_local_545: Uint8Array = undefined as unknown as Uint8Array;
    {
    const __sdf_scoped_544: __SdfMaybe<__sdf_public_type_690> = (__sdf_nominal_unwrap_327(__sdf_p_203)).__sdf_field_331;
    __sdf_local_545 = ((): Uint8Array => {
    const __sdf_match_87 = __sdf_scoped_544;
switch ((__sdf_match_87).sdf_tag) {
case 1: {
    const __sdf_scoped_215: __sdf_public_type_690 = (__sdf_match_87).sdf_payload;
    return ((): Uint8Array => {
    const __sdf_match_90 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_352(__sdf_scoped_215, __sdf_p_204);
})();
switch ((__sdf_match_90).sdf_tag) {
case 1: {
    const __sdf_local_216 = __sdf_bytes_copy((__sdf_match_90).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_216;
})();
}
case 2: {
    const __sdf_local_217 = (__sdf_match_90).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_217;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
}
case 0: {
    return ((): Uint8Array => {
    void undefined;
    return __sdf_public_fn_347();
})();
}
}
throw new TypeError("invalid match tag");
})();
    }
    return __sdf_local_545;
})();
    const __sdf_local_222 = ((): ReadonlyArray<Uint8Array> => {
    void undefined;
    return __sdf_seq_generate(((): bigint => {
    const __sdf_local_546 = ((): ReadonlyArray<__sdf_public_type_318> => {
    void undefined;
    return __sdf_seq_copy((__sdf_nominal_unwrap_327(__sdf_p_203)).__sdf_field_332, (__sdf_copy_0: __sdf_public_type_318): __sdf_public_type_318 => {
    return __sdf_copy_0;
});
})();
    void undefined;
    return __sdf_seq_len(__sdf_local_546);
})(), (__sdf_local_219: bigint): Uint8Array => {
    return ((): Uint8Array => {
    const __sdf_match_137 = ((): __SdfOutcome<Uint8Array, string> => {
    const __sdf_arg_138_0_0 = __sdf_u64(BigInt(((): bigint => {
    void undefined;
    return __sdf_local_219;
})()));
    void __sdf_seq_read((__sdf_nominal_unwrap_327(__sdf_p_203)).__sdf_field_332, __sdf_arg_138_0_0);
    return __sdf_public_fn_355(__sdf_seq_read((__sdf_nominal_unwrap_327(__sdf_p_203)).__sdf_field_332, __sdf_arg_138_0_0), __sdf_p_204);
})();
switch ((__sdf_match_137).sdf_tag) {
case 1: {
    const __sdf_local_220 = __sdf_bytes_copy((__sdf_match_137).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_220;
})();
}
case 2: {
    const __sdf_local_221 = (__sdf_match_137).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_221;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
});
})();
    const __sdf_local_226 = ((): ReadonlyArray<Uint8Array> => {
    void undefined;
    return __sdf_seq_generate(((): bigint => {
    const __sdf_local_547 = ((): ReadonlyArray<__sdf_public_type_314> => {
    void undefined;
    return __sdf_seq_copy((__sdf_nominal_unwrap_327(__sdf_p_203)).__sdf_field_333, (__sdf_copy_0: __sdf_public_type_314): __sdf_public_type_314 => {
    return __sdf_copy_0;
});
})();
    void undefined;
    return __sdf_seq_len(__sdf_local_547);
})(), (__sdf_local_223: bigint): Uint8Array => {
    return ((): Uint8Array => {
    const __sdf_match_183 = ((): __SdfOutcome<Uint8Array, string> => {
    const __sdf_arg_184_0_0 = __sdf_u64(BigInt(((): bigint => {
    void undefined;
    return __sdf_local_223;
})()));
    void __sdf_seq_read((__sdf_nominal_unwrap_327(__sdf_p_203)).__sdf_field_333, __sdf_arg_184_0_0);
    return __sdf_public_fn_354(__sdf_seq_read((__sdf_nominal_unwrap_327(__sdf_p_203)).__sdf_field_333, __sdf_arg_184_0_0));
})();
switch ((__sdf_match_183).sdf_tag) {
case 1: {
    const __sdf_local_224 = __sdf_bytes_copy((__sdf_match_183).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_224;
})();
}
case 2: {
    const __sdf_local_225 = (__sdf_match_183).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_225;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
});
})();
    const __sdf_local_230 = ((): ReadonlyArray<Uint8Array> => {
    void undefined;
    return __sdf_seq_generate(((): bigint => {
    const __sdf_local_548 = ((): ReadonlyArray<__sdf_public_type_324> => {
    void undefined;
    return __sdf_seq_copy((__sdf_nominal_unwrap_327(__sdf_p_203)).__sdf_field_334, (__sdf_copy_0: __sdf_public_type_324): __sdf_public_type_324 => {
    return __sdf_copy_0;
});
})();
    void undefined;
    return __sdf_seq_len(__sdf_local_548);
})(), (__sdf_local_227: bigint): Uint8Array => {
    return ((): Uint8Array => {
    const __sdf_match_229 = ((): __SdfOutcome<Uint8Array, string> => {
    const __sdf_arg_230_0_0 = __sdf_u64(BigInt(((): bigint => {
    void undefined;
    return __sdf_local_227;
})()));
    void __sdf_seq_read((__sdf_nominal_unwrap_327(__sdf_p_203)).__sdf_field_334, __sdf_arg_230_0_0);
    return __sdf_public_fn_357(__sdf_seq_read((__sdf_nominal_unwrap_327(__sdf_p_203)).__sdf_field_334, __sdf_arg_230_0_0), __sdf_p_204);
})();
switch ((__sdf_match_229).sdf_tag) {
case 1: {
    const __sdf_local_228 = __sdf_bytes_copy((__sdf_match_229).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_228;
})();
}
case 2: {
    const __sdf_local_229 = (__sdf_match_229).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_229;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
});
})();
    return __sdf_public_fn_349(((): ReadonlyArray<string> => {
    const __sdf_local_549 = ((): string => {
    void undefined;
    return "severity";
})();
    const __sdf_local_550 = ((): string => {
    void undefined;
    return "code";
})();
    const __sdf_local_551 = ((): string => {
    void undefined;
    return "message";
})();
    const __sdf_local_552 = ((): string => {
    void undefined;
    return "primary";
})();
    const __sdf_local_553 = ((): string => {
    void undefined;
    return "labels";
})();
    const __sdf_local_554 = ((): string => {
    void undefined;
    return "notes";
})();
    const __sdf_local_555 = ((): string => {
    void undefined;
    return "fixes";
})();
    void undefined;
    return ([__sdf_local_549, __sdf_local_550, __sdf_local_551, __sdf_local_552, __sdf_local_553, __sdf_local_554, __sdf_local_555] as ReadonlyArray<string>);
})(), ((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_556 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_207;
})();
    const __sdf_local_557 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_211;
})();
    const __sdf_local_558 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_214;
})();
    const __sdf_local_559 = ((): Uint8Array => {
    void undefined;
    return __sdf_local_218;
})();
    const __sdf_local_560 = ((): Uint8Array => {
    return __sdf_public_fn_348(__sdf_local_222);
})();
    const __sdf_local_561 = ((): Uint8Array => {
    return __sdf_public_fn_348(__sdf_local_226);
})();
    const __sdf_local_562 = ((): Uint8Array => {
    return __sdf_public_fn_348(__sdf_local_230);
})();
    void undefined;
    return ([__sdf_local_556, __sdf_local_557, __sdf_local_558, __sdf_local_559, __sdf_local_560, __sdf_local_561, __sdf_local_562] as ReadonlyArray<Uint8Array>);
})());
    } catch (transfer) {
        if (transfer instanceof __SdfFunctionReturn && transfer.token === __sdf_return_token) return transfer.value as __SdfOutcome<Uint8Array, string>;
        throw transfer;
    }
  }
function __sdf_public_fn_359(__sdf_p_231: __sdf_public_type_335, __sdf_p_232: ReadonlyArray<__sdf_public_type_337>): __SdfOutcome<Uint8Array, string> {
    const __sdf_return_token = Symbol();
    try {
    const __sdf_local_236 = ((): ReadonlyArray<Uint8Array> => {
    void undefined;
    return __sdf_seq_generate(((): bigint => {
    const __sdf_local_563 = ((): ReadonlyArray<__sdf_public_type_327> => {
    void undefined;
    return __sdf_seq_copy((__sdf_nominal_unwrap_335(__sdf_p_231)).__sdf_field_336, (__sdf_copy_0: __sdf_public_type_327): __sdf_public_type_327 => {
    return __sdf_copy_0;
});
})();
    void undefined;
    return __sdf_seq_len(__sdf_local_563);
})(), (__sdf_local_233: bigint): Uint8Array => {
    return ((): Uint8Array => {
    const __sdf_match_21 = ((): __SdfOutcome<Uint8Array, string> => {
    const __sdf_arg_22_0_0 = __sdf_u64(BigInt(((): bigint => {
    void undefined;
    return __sdf_local_233;
})()));
    void __sdf_seq_read((__sdf_nominal_unwrap_335(__sdf_p_231)).__sdf_field_336, __sdf_arg_22_0_0);
    return __sdf_public_fn_358(__sdf_seq_read((__sdf_nominal_unwrap_335(__sdf_p_231)).__sdf_field_336, __sdf_arg_22_0_0), __sdf_p_232);
})();
switch ((__sdf_match_21).sdf_tag) {
case 1: {
    const __sdf_local_234 = __sdf_bytes_copy((__sdf_match_21).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_234;
})();
}
case 2: {
    const __sdf_local_235 = (__sdf_match_21).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_235;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
});
})();
    return __sdf_public_fn_349(((): ReadonlyArray<string> => {
    const __sdf_local_564 = ((): string => {
    void undefined;
    return "diagnostics";
})();
    void undefined;
    return ([__sdf_local_564] as ReadonlyArray<string>);
})(), ((): ReadonlyArray<Uint8Array> => {
    const __sdf_local_565 = ((): Uint8Array => {
    return __sdf_public_fn_348(__sdf_local_236);
})();
    void undefined;
    return ([__sdf_local_565] as ReadonlyArray<Uint8Array>);
})());
    } catch (transfer) {
        if (transfer instanceof __SdfFunctionReturn && transfer.token === __sdf_return_token) return transfer.value as __SdfOutcome<Uint8Array, string>;
        throw transfer;
    }
  }
function __sdf_public_fn_360(__sdf_p_237: string, __sdf_p_238: string): __sdf_public_type_311 {
    sdfValidateString(__sdf_p_237);
    sdfValidateString(__sdf_p_238);
    return ((): __sdf_public_type_311 => {
    const __sdf_local_566 = ((): string => {
    void undefined;
    return __sdf_p_237;
})();
    const __sdf_local_567 = ((): string => {
    void undefined;
    return __sdf_p_238;
})();
    void undefined;
    return __sdf_nominal_wrap_311({__sdf_field_312: __sdf_local_566, __sdf_field_313: __sdf_local_567});
})();
  }
function __sdf_public_fn_361(__sdf_p_239: string, __sdf_p_240: __SdfMaybe<string>, __sdf_p_241: ReadonlyArray<__sdf_public_type_311>): __sdf_public_type_314 {
    sdfValidateString(__sdf_p_239);
    return ((): __sdf_public_type_314 => {
    const __sdf_local_568 = ((): string => {
    void undefined;
    return __sdf_p_239;
})();
    const __sdf_local_569 = ((): __SdfMaybe<string> => {
    void undefined;
    return __sdf_p_240;
})();
    const __sdf_local_570 = ((): ReadonlyArray<__sdf_public_type_311> => {
    void undefined;
    return __sdf_p_241;
})();
    void undefined;
    return __sdf_nominal_wrap_314({__sdf_field_315: __sdf_local_568, __sdf_field_316: __sdf_local_569, __sdf_field_317: __sdf_local_570});
})();
  }
function __sdf_public_fn_362(__sdf_p_242: __sdf_public_type_690, __sdf_p_243: __SdfMaybe<__sdf_public_type_314>): __sdf_public_type_318 {
    return ((): __sdf_public_type_318 => {
    const __sdf_local_571 = ((): __sdf_public_type_690 => {
    void undefined;
    return __sdf_p_242;
})();
    const __sdf_local_572 = ((): __SdfMaybe<__sdf_public_type_314> => {
    void undefined;
    return __sdf_p_243;
})();
    void undefined;
    return __sdf_nominal_wrap_318({__sdf_field_319: __sdf_local_571, __sdf_field_320: __sdf_local_572});
})();
  }
function __sdf_public_fn_363(__sdf_p_244: __sdf_public_type_690, __sdf_p_245: string): __sdf_public_type_321 {
    sdfValidateString(__sdf_p_245);
    return ((): __sdf_public_type_321 => {
    const __sdf_local_573 = ((): __sdf_public_type_690 => {
    void undefined;
    return __sdf_p_244;
})();
    const __sdf_local_574 = ((): string => {
    void undefined;
    return __sdf_p_245;
})();
    void undefined;
    return __sdf_nominal_wrap_321({__sdf_field_322: __sdf_local_573, __sdf_field_323: __sdf_local_574});
})();
  }
function __sdf_public_fn_364(__sdf_p_246: __sdf_public_type_314, __sdf_p_247: ReadonlyArray<__sdf_public_type_321>): __sdf_public_type_324 {
    return ((): __sdf_public_type_324 => {
    const __sdf_local_575 = ((): __sdf_public_type_314 => {
    void undefined;
    return __sdf_p_246;
})();
    const __sdf_local_576 = ((): ReadonlyArray<__sdf_public_type_321> => {
    void undefined;
    return __sdf_p_247;
})();
    void undefined;
    return __sdf_nominal_wrap_324({__sdf_field_325: __sdf_local_575, __sdf_field_326: __sdf_local_576});
})();
  }
function __sdf_public_fn_365(__sdf_p_248: string, __sdf_p_249: __SdfMaybe<string>, __sdf_p_250: __sdf_public_type_314, __sdf_p_251: __SdfMaybe<__sdf_public_type_690>, __sdf_p_252: ReadonlyArray<__sdf_public_type_318>, __sdf_p_253: ReadonlyArray<__sdf_public_type_314>, __sdf_p_254: ReadonlyArray<__sdf_public_type_324>): __sdf_public_type_327 {
    sdfValidateString(__sdf_p_248);
    return ((): __sdf_public_type_327 => {
    const __sdf_local_577 = ((): string => {
    void undefined;
    return __sdf_p_248;
})();
    const __sdf_local_578 = ((): __SdfMaybe<string> => {
    void undefined;
    return __sdf_p_249;
})();
    const __sdf_local_579 = ((): __sdf_public_type_314 => {
    void undefined;
    return __sdf_p_250;
})();
    const __sdf_local_580 = ((): __SdfMaybe<__sdf_public_type_690> => {
    void undefined;
    return __sdf_p_251;
})();
    const __sdf_local_581 = ((): ReadonlyArray<__sdf_public_type_318> => {
    void undefined;
    return __sdf_p_252;
})();
    const __sdf_local_582 = ((): ReadonlyArray<__sdf_public_type_314> => {
    void undefined;
    return __sdf_p_253;
})();
    const __sdf_local_583 = ((): ReadonlyArray<__sdf_public_type_324> => {
    void undefined;
    return __sdf_p_254;
})();
    void undefined;
    return __sdf_nominal_wrap_327({__sdf_field_328: __sdf_local_577, __sdf_field_329: __sdf_local_578, __sdf_field_330: __sdf_local_579, __sdf_field_331: __sdf_local_580, __sdf_field_332: __sdf_local_581, __sdf_field_333: __sdf_local_582, __sdf_field_334: __sdf_local_583});
})();
  }
function __sdf_public_fn_366(__sdf_p_255: ReadonlyArray<__sdf_public_type_327>): __sdf_public_type_335 {
    return ((): __sdf_public_type_335 => {
    const __sdf_local_584 = ((): ReadonlyArray<__sdf_public_type_327> => {
    void undefined;
    return __sdf_p_255;
})();
    void undefined;
    return __sdf_nominal_wrap_335({__sdf_field_336: __sdf_local_584});
})();
  }
function __sdf_public_fn_367(__sdf_p_256: string, __sdf_p_257: Uint8Array): __sdf_public_type_337 {
    sdfValidateString(__sdf_p_256);
    return ((): __sdf_public_type_337 => {
    const __sdf_local_585 = ((): string => {
    void undefined;
    return __sdf_p_256;
})();
    const __sdf_local_586 = ((): Uint8Array => {
    void undefined;
    return __sdf_p_257;
})();
    void undefined;
    return __sdf_nominal_wrap_337({__sdf_field_338: __sdf_local_585, __sdf_field_339: __sdf_local_586});
})();
  }
function __sdf_public_fn_368(__sdf_p_258: string): __SdfOutcome<Uint8Array, string> {
    sdfValidateString(__sdf_p_258);
    return ((): __SdfOutcome<Uint8Array, string> => {
    const __sdf_match_1 = ((): __SdfOutcome<Uint8Array, __sdf_public_type_7> => {
    void undefined;
    return __sdf_public_fn_685(((): string => {
    void undefined;
    return ((): string => {
    void undefined;
    return __sdf_p_258;
})();
})(), ((): bigint => {
    void undefined;
    return 18446744073709551615n;
})());
})();
switch ((__sdf_match_1).sdf_tag) {
case 1: {
    const __sdf_local_259 = __sdf_bytes_copy((__sdf_match_1).sdf_success);
    return ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 1, sdf_success: ((): Uint8Array => {
    void undefined;
    return __sdf_local_259;
})()} as __SdfOutcome<Uint8Array, string>);
})();
}
case 2: {
    return ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-text";
})()} as __SdfOutcome<Uint8Array, string>);
})();
}
}
throw new TypeError("invalid match tag");
})();
  }
function __sdf_public_fn_369(__sdf_p_260: Uint8Array): __SdfOutcome<string, string> {
    return ((): __SdfOutcome<string, string> => {
    const __sdf_match_1 = ((): __SdfOutcome<string, __sdf_public_type_7> => {
    void undefined;
    return __sdf_public_fn_686(((): Uint8Array => {
    void undefined;
    return ((): Uint8Array => {
    void undefined;
    return __sdf_bytes_copy(__sdf_p_260);
})();
})(), ((): bigint => {
    void undefined;
    return 18446744073709551615n;
})());
})();
switch ((__sdf_match_1).sdf_tag) {
case 1: {
    const __sdf_local_261 = (__sdf_match_1).sdf_success;
    return ((): __SdfOutcome<string, string> => {
    void undefined;
    return ({sdf_tag: 1, sdf_success: ((): string => {
    void undefined;
    return __sdf_local_261;
})()} as __SdfOutcome<string, string>);
})();
}
case 2: {
    return ((): __SdfOutcome<string, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "invalid-text";
})()} as __SdfOutcome<string, string>);
})();
}
}
throw new TypeError("invalid match tag");
})();
  }
function __sdf_public_fn_370(__sdf_p_262: ReadonlyArray<Uint8Array>): Uint8Array {
    let __sdf_local_263: Uint8Array = new Uint8Array([]);
    for (const __sdf_each_264 of ((): ReadonlyArray<Uint8Array> => {
    void undefined;
    return __sdf_seq_copy(__sdf_p_262, (__sdf_copy_0: Uint8Array): Uint8Array => {
    return __sdf_bytes_copy(__sdf_copy_0);
});
})()) {
    const __sdf_local_264 = __sdf_bytes_copy(__sdf_each_264);
    void ((): Uint8Array => {
    const __sdf_local_588 = ((): Uint8Array => {
    void undefined;
    return __sdf_public_fn_687(((): Uint8Array => {
    void undefined;
    return __sdf_local_263;
})(), ((): Uint8Array => {
    void undefined;
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_264;
})();
})());
})();
    void undefined;
    __sdf_local_263 = __sdf_local_588;
    return __sdf_local_263;
})();
    }
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_263;
})();
  }
function __sdf_public_fn_371(__sdf_p_265: bigint): Uint8Array {
    __sdf_u64(__sdf_p_265);
    let __sdf_local_266: bigint = ((): bigint => {
    void undefined;
    return ((): bigint => {
    void undefined;
    return __sdf_p_265;
})();
})();
    let __sdf_local_267: Uint8Array = new Uint8Array([]);
    {
    const __sdf_loop_token_589 = Symbol();
while (true) {
    try {
    const __sdf_local_268 = ((): number => {
    const __sdf_local_596 = ((): bigint => {
    const __sdf_local_594 = ((): bigint => {
    void undefined;
    return 48n;
})();
    const __sdf_local_595 = ((): bigint => {
    const __sdf_local_592 = ((): bigint => {
    void undefined;
    return __sdf_local_266;
})();
    const __sdf_local_593 = ((): bigint => {
    void undefined;
    return 10n;
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_592), BigInt(__sdf_local_593), "%", 0n));
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_594), BigInt(__sdf_local_595), "+", 0n));
})();
    void undefined;
    return __sdf_u8(Number(__sdf_local_596));
})();
    void ((): Uint8Array => {
    const __sdf_local_597 = ((): Uint8Array => {
    void undefined;
    return __sdf_public_fn_687(new Uint8Array([((): number => {
    void undefined;
    return __sdf_local_268;
})()]), ((): Uint8Array => {
    void undefined;
    return __sdf_local_267;
})());
})();
    void undefined;
    __sdf_local_267 = __sdf_local_597;
    return __sdf_local_267;
})();
    void ((): bigint => {
    const __sdf_local_600 = ((): bigint => {
    const __sdf_local_598 = ((): bigint => {
    void undefined;
    return __sdf_local_266;
})();
    const __sdf_local_599 = ((): bigint => {
    void undefined;
    return 10n;
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_598), BigInt(__sdf_local_599), "/", 0n));
})();
    void undefined;
    __sdf_local_266 = __sdf_local_600;
    return __sdf_local_266;
})();
    } catch (transfer) {
        if (!(transfer instanceof __SdfLoopTransfer) || transfer.token !== __sdf_loop_token_589) throw transfer;
        if (!transfer.continuing) break;
    }
    try {
    if (!(((): boolean => {
    const __sdf_local_590 = ((): bigint => {
    void undefined;
    return __sdf_local_266;
})();
    const __sdf_local_591 = __sdf_u64(BigInt(((): number => {
    void undefined;
    return 0;
})()));
    void undefined;
    return (__sdf_local_590 > __sdf_local_591);
})())) {
    break;
    }
    } catch (transfer) {
        if (!(transfer instanceof __SdfLoopTransfer) || transfer.token !== __sdf_loop_token_589) throw transfer;
        if (!transfer.continuing) break;
    }
    }
    }
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_267;
})();
  }
function __sdf_public_fn_372(__sdf_p_269: number): number {
    __sdf_u8(__sdf_p_269);
    return ((): number => {
    void undefined;
    return ((): number => {
if (((): boolean => {
    const __sdf_local_601 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_p_269;
})()));
    const __sdf_local_602 = ((): number => {
    void undefined;
    return 10;
})();
    void undefined;
    return (__sdf_local_601 < __sdf_local_602);
})()) {
    return ((): number => {
    const __sdf_local_605 = ((): number => {
    const __sdf_local_603 = ((): number => {
    void undefined;
    return 48;
})();
    const __sdf_local_604 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_p_269;
})()));
    void undefined;
    return __sdf_i32(Number(__sdf_integer_op(BigInt(__sdf_local_603), BigInt(__sdf_local_604), "+", -2147483648n)));
})();
    void undefined;
    return __sdf_u8(Number(__sdf_local_605));
})();
} else {
    return ((): number => {
    const __sdf_local_608 = ((): number => {
    const __sdf_local_606 = ((): number => {
    void undefined;
    return 87;
})();
    const __sdf_local_607 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_p_269;
})()));
    void undefined;
    return __sdf_i32(Number(__sdf_integer_op(BigInt(__sdf_local_606), BigInt(__sdf_local_607), "+", -2147483648n)));
})();
    void undefined;
    return __sdf_u8(Number(__sdf_local_608));
})();
}
})();
})();
  }
function __sdf_public_fn_373(__sdf_p_270: string): __SdfOutcome<Uint8Array, string> {
    sdfValidateString(__sdf_p_270);
    const __sdf_return_token = Symbol();
    try {
    const __sdf_local_273 = ((): Uint8Array => {
    const __sdf_match_2 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_368(__sdf_p_270);
})();
switch ((__sdf_match_2).sdf_tag) {
case 1: {
    const __sdf_local_271 = __sdf_bytes_copy((__sdf_match_2).sdf_success);
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_271;
})();
}
case 2: {
    const __sdf_local_272 = (__sdf_match_2).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_272;
})()} as __SdfOutcome<Uint8Array, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    let __sdf_local_274: Uint8Array = new Uint8Array([((): number => {
    void undefined;
    return 34;
})()]);
    {
    let __sdf_local_275 = ((): bigint => {
    void undefined;
    return 0n;
})();
    while (((): boolean => {
    const __sdf_local_610 = ((): bigint => {
    void undefined;
    return __sdf_local_275;
})();
    const __sdf_local_611 = __sdf_bytes_len(((): Uint8Array => {
    void undefined;
    return __sdf_local_273;
})());
    void undefined;
    return (__sdf_local_610 < __sdf_local_611);
})()) {
    const __sdf_local_276 = __sdf_bytes_read(((): Uint8Array => {
    void undefined;
    return __sdf_local_273;
})(), ((): bigint => {
    void undefined;
    return __sdf_local_275;
})());
    const __sdf_local_277 = ((): Uint8Array => {
    void undefined;
    return ((): Uint8Array => {
if (((): boolean => {
    const __sdf_local_612 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_276;
})()));
    const __sdf_local_613 = ((): number => {
    void undefined;
    return 32;
})();
    void undefined;
    return (__sdf_local_612 < __sdf_local_613);
})()) {
    return new Uint8Array([((): number => {
    void undefined;
    return 92;
})(), ((): number => {
    void undefined;
    return 117;
})(), ((): number => {
    void undefined;
    return 48;
})(), ((): number => {
    void undefined;
    return 48;
})(), __sdf_public_fn_372(((): number => {
    const __sdf_local_616 = ((): number => {
    const __sdf_local_614 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_276;
})()));
    const __sdf_local_615 = ((): number => {
    void undefined;
    return 16;
})();
    void undefined;
    return __sdf_i32(Number(__sdf_integer_op(BigInt(__sdf_local_614), BigInt(__sdf_local_615), "/", -2147483648n)));
})();
    void undefined;
    return __sdf_u8(Number(__sdf_local_616));
})()), __sdf_public_fn_372(((): number => {
    const __sdf_local_619 = ((): number => {
    const __sdf_local_617 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_276;
})()));
    const __sdf_local_618 = ((): number => {
    void undefined;
    return 16;
})();
    void undefined;
    return __sdf_i32(Number(__sdf_integer_op(BigInt(__sdf_local_617), BigInt(__sdf_local_618), "%", -2147483648n)));
})();
    void undefined;
    return __sdf_u8(Number(__sdf_local_619));
})())]);
} else {
    return ((): Uint8Array => {
    void undefined;
    return ((): Uint8Array => {
if (((): boolean => {
    const __sdf_local_620 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_276;
})()));
    const __sdf_local_621 = ((): number => {
    void undefined;
    return 34;
})();
    void undefined;
    return (__sdf_local_620 === __sdf_local_621);
})()) {
    return new Uint8Array([((): number => {
    void undefined;
    return 92;
})(), ((): number => {
    void undefined;
    return __sdf_local_276;
})()]);
} else {
    return ((): Uint8Array => {
    void undefined;
    return ((): Uint8Array => {
if (((): boolean => {
    const __sdf_local_622 = __sdf_i32(Number(((): number => {
    void undefined;
    return __sdf_local_276;
})()));
    const __sdf_local_623 = ((): number => {
    void undefined;
    return 92;
})();
    void undefined;
    return (__sdf_local_622 === __sdf_local_623);
})()) {
    return new Uint8Array([((): number => {
    void undefined;
    return 92;
})(), ((): number => {
    void undefined;
    return __sdf_local_276;
})()]);
} else {
    return new Uint8Array([((): number => {
    void undefined;
    return __sdf_local_276;
})()]);
}
})();
})();
}
})();
})();
}
})();
})();
    void ((): Uint8Array => {
    const __sdf_local_624 = ((): Uint8Array => {
    void undefined;
    return __sdf_public_fn_687(((): Uint8Array => {
    void undefined;
    return __sdf_local_274;
})(), ((): Uint8Array => {
    void undefined;
    return __sdf_local_277;
})());
})();
    void undefined;
    __sdf_local_274 = __sdf_local_624;
    return __sdf_local_274;
})();
    __sdf_local_275 = __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_275), BigInt(1n), "+", 0n));
    }
    }
    return ((): __SdfOutcome<Uint8Array, string> => {
    void undefined;
    return ({sdf_tag: 1, sdf_success: ((): Uint8Array => {
    void undefined;
    return __sdf_public_fn_687(((): Uint8Array => {
    void undefined;
    return __sdf_local_274;
})(), new Uint8Array([((): number => {
    void undefined;
    return 34;
})()]));
})()} as __SdfOutcome<Uint8Array, string>);
})();
    } catch (transfer) {
        if (transfer instanceof __SdfFunctionReturn && transfer.token === __sdf_return_token) return transfer.value as __SdfOutcome<Uint8Array, string>;
        throw transfer;
    }
  }
function __sdf_public_fn_374(__sdf_p_278: __sdf_public_type_335, __sdf_p_279: ReadonlyArray<__sdf_public_type_337>): __SdfOutcome<string, string> {
    return ((): __SdfOutcome<string, string> => {
    const __sdf_match_1 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_346(__sdf_p_278, __sdf_p_279);
})();
switch ((__sdf_match_1).sdf_tag) {
case 1: {
    const __sdf_local_280 = __sdf_bytes_copy((__sdf_match_1).sdf_success);
    return ((): __SdfOutcome<string, string> => {
    return __sdf_public_fn_369(__sdf_local_280);
})();
}
case 2: {
    const __sdf_local_281 = (__sdf_match_1).sdf_failure;
    return ((): __SdfOutcome<string, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_281;
})()} as __SdfOutcome<string, string>);
})();
}
}
throw new TypeError("invalid match tag");
})();
  }
function __sdf_public_fn_375(__sdf_p_282: __sdf_public_type_335, __sdf_p_283: ReadonlyArray<__sdf_public_type_337>): __SdfOutcome<string, string> {
    return ((): __SdfOutcome<string, string> => {
    const __sdf_match_1 = ((): __SdfOutcome<Uint8Array, string> => {
    return __sdf_public_fn_359(__sdf_p_282, __sdf_p_283);
})();
switch ((__sdf_match_1).sdf_tag) {
case 1: {
    const __sdf_local_284 = __sdf_bytes_copy((__sdf_match_1).sdf_success);
    return ((): __SdfOutcome<string, string> => {
    return __sdf_public_fn_369(__sdf_local_284);
})();
}
case 2: {
    const __sdf_local_285 = (__sdf_match_1).sdf_failure;
    return ((): __SdfOutcome<string, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_285;
})()} as __SdfOutcome<string, string>);
})();
}
}
throw new TypeError("invalid match tag");
})();
  }
function __sdf_public_fn_376(__sdf_p_286: string): undefined {
    sdfValidateString(__sdf_p_286);
    void ((): undefined => {
    void undefined;
    return __sdf_public_fn_678(((): string => {
    void undefined;
    return __sdf_p_286;
})());
})();
    return undefined;
  }
function __sdf_public_fn_377(__sdf_p_287: __sdf_public_type_690, __sdf_p_288: ReadonlyArray<__sdf_public_type_337>): __SdfOutcome<__sdf_public_type_340, string> {
    const __sdf_return_token = Symbol();
    try {
    void ((): undefined => {
    {
    const __sdf_scoped_672: __SdfMaybe<__sdf_public_type_693> = (__sdf_nominal_unwrap_690(__sdf_p_287)).__sdf_field_715;
    void ((): undefined => {
    const __sdf_match_7 = __sdf_scoped_672;
switch ((__sdf_match_7).sdf_tag) {
case 1: {
    const __sdf_scoped_289: __sdf_public_type_693 = (__sdf_match_7).sdf_payload;
    {
    }
    {
    const __sdf_loop_token_625 = Symbol();
    for (const __sdf_each_290 of ((): ReadonlyArray<__sdf_public_type_337> => {
    void undefined;
    return __sdf_seq_copy(__sdf_p_288, (__sdf_copy_0: __sdf_public_type_337): __sdf_public_type_337 => {
    return __sdf_copy_0;
});
})()) {
    const __sdf_local_290 = __sdf_each_290;
    try {
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_627 = ((): string => {
    const __sdf_local_626 = ((): __sdf_public_type_337 => {
    void undefined;
    return __sdf_local_290;
})();
    void undefined;
    return (__sdf_nominal_unwrap_337(__sdf_local_626)).__sdf_field_338;
})();
    const __sdf_local_628 = ((): string => {
    void undefined;
    return (__sdf_nominal_unwrap_690(__sdf_p_287)).__sdf_field_712;
})();
    void undefined;
    return (__sdf_local_627 !== __sdf_local_628);
})()) {
    throw new __SdfLoopTransfer(__sdf_loop_token_625, true);
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    const __sdf_local_291 = ((): string => {
    void undefined;
    return ((): string => {
    void undefined;
    return (__sdf_nominal_unwrap_690(__sdf_p_287)).__sdf_field_712;
})();
})();
    const __sdf_local_292 = ((): Uint8Array => {
    void undefined;
    return ((): Uint8Array => {
    const __sdf_local_629 = ((): __sdf_public_type_337 => {
    void undefined;
    return __sdf_local_290;
})();
    void undefined;
    return __sdf_bytes_copy((__sdf_nominal_unwrap_337(__sdf_local_629)).__sdf_field_339);
})();
})();
    const __sdf_local_293 = ((): bigint => {
    void undefined;
    return ((): bigint => {
    void undefined;
    return (__sdf_nominal_unwrap_690(__sdf_p_287)).__sdf_field_713;
})();
})();
    const __sdf_local_294 = ((): bigint => {
    void undefined;
    return ((): bigint => {
    void undefined;
    return (__sdf_nominal_unwrap_690(__sdf_p_287)).__sdf_field_714;
})();
})();
    const __sdf_local_297 = ((): __sdf_public_type_690 => {
    const __sdf_match_111 = ((): __SdfOutcome<__sdf_public_type_690, string> => {
    void undefined;
    return __sdf_public_fn_699(((): string => {
    void undefined;
    return ((): string => {
    void undefined;
    return __sdf_local_291;
})();
})(), ((): Uint8Array => {
    void undefined;
    return ((): Uint8Array => {
    void undefined;
    return __sdf_local_292;
})();
})(), ((): bigint => {
    void undefined;
    return ((): bigint => {
    void undefined;
    return __sdf_local_293;
})();
})(), ((): bigint => {
    void undefined;
    return __sdf_local_294;
})());
})();
switch ((__sdf_match_111).sdf_tag) {
case 1: {
    const __sdf_local_295 = (__sdf_match_111).sdf_success;
    return ((): __sdf_public_type_690 => {
    void undefined;
    return __sdf_local_295;
})();
}
case 2: {
    const __sdf_local_296 = (__sdf_match_111).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_340, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_296;
})()} as __SdfOutcome<__sdf_public_type_340, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_631 = ((): Uint8Array => {
    const __sdf_local_630 = ((): __sdf_public_type_690 => {
    void undefined;
    return __sdf_local_297;
})();
    void undefined;
    return __sdf_bytes_copy((__sdf_nominal_unwrap_690(__sdf_local_630)).__sdf_field_716);
})();
    const __sdf_local_632 = ((): Uint8Array => {
    void undefined;
    return __sdf_bytes_copy((__sdf_nominal_unwrap_690(__sdf_p_287)).__sdf_field_716);
})();
    void undefined;
    return (!__sdf_bytes_equal(__sdf_local_631, __sdf_local_632));
})()) {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_340, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return "source-snapshot-mismatch";
})()} as __SdfOutcome<__sdf_public_type_340, string>);
})());
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    let __sdf_local_298: bigint = ((): bigint => {
    void undefined;
    return 0n;
})();
    {
    let __sdf_local_299 = ((): bigint => {
    void undefined;
    return 0n;
})();
    while (((): boolean => {
    const __sdf_local_634 = ((): bigint => {
    void undefined;
    return __sdf_local_299;
})();
    const __sdf_local_635 = ((): bigint => {
    void undefined;
    return __sdf_local_293;
})();
    void undefined;
    return (__sdf_local_634 < __sdf_local_635);
})()) {
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_636 = __sdf_i32(Number(__sdf_bytes_read(((): Uint8Array => {
    void undefined;
    return __sdf_local_292;
})(), ((): bigint => {
    void undefined;
    return __sdf_local_299;
})())));
    const __sdf_local_637 = ((): number => {
    void undefined;
    return 10;
})();
    void undefined;
    return (__sdf_local_636 === __sdf_local_637);
})()) {
    void ((): bigint => {
    const __sdf_local_640 = ((): bigint => {
    const __sdf_local_638 = ((): bigint => {
    void undefined;
    return __sdf_local_299;
})();
    const __sdf_local_639 = ((): bigint => {
    void undefined;
    return 1n;
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_638), BigInt(__sdf_local_639), "+", 0n));
})();
    void undefined;
    __sdf_local_298 = __sdf_local_640;
    return __sdf_local_298;
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    __sdf_local_299 = __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_299), BigInt(1n), "+", 0n));
    }
    }
    let __sdf_local_300: bigint = ((): bigint => {
    void undefined;
    return __sdf_local_293;
})();
    while (((): boolean => {
    void undefined;
    return ((): boolean => {
if (((): boolean => {
    const __sdf_local_642 = ((): bigint => {
    void undefined;
    return __sdf_local_300;
})();
    const __sdf_local_643 = __sdf_bytes_len(((): Uint8Array => {
    void undefined;
    return __sdf_local_292;
})());
    void undefined;
    return (__sdf_local_642 < __sdf_local_643);
})()) {
    return ((): boolean => {
    void undefined;
    return ((): boolean => {
if (((): boolean => {
    const __sdf_local_644 = __sdf_i32(Number(__sdf_bytes_read(((): Uint8Array => {
    void undefined;
    return __sdf_local_292;
})(), ((): bigint => {
    void undefined;
    return __sdf_local_300;
})())));
    const __sdf_local_645 = ((): number => {
    void undefined;
    return 10;
})();
    void undefined;
    return (__sdf_local_644 !== __sdf_local_645);
})()) {
    void ((): bigint => {
    const __sdf_local_648 = ((): bigint => {
    const __sdf_local_646 = ((): bigint => {
    void undefined;
    return __sdf_local_300;
})();
    const __sdf_local_647 = ((): bigint => {
    void undefined;
    return 1n;
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_646), BigInt(__sdf_local_647), "+", 0n));
})();
    void undefined;
    __sdf_local_300 = __sdf_local_648;
    return __sdf_local_300;
})();
    return ((): boolean => {
    void undefined;
    return true;
})();
} else {
    return ((): boolean => {
    void undefined;
    return false;
})();
}
})();
})();
} else {
    return ((): boolean => {
    void undefined;
    return false;
})();
}
})();
})()) {
    }
    void ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_649 = ((): bigint => {
    void undefined;
    return __sdf_local_300;
})();
    const __sdf_local_650 = __sdf_bytes_len(((): Uint8Array => {
    void undefined;
    return __sdf_local_292;
})());
    void undefined;
    return (__sdf_local_649 < __sdf_local_650);
})()) {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_651 = ((): bigint => {
    void undefined;
    return __sdf_local_300;
})();
    const __sdf_local_652 = ((): bigint => {
    void undefined;
    return __sdf_local_298;
})();
    void undefined;
    return (__sdf_local_651 > __sdf_local_652);
})()) {
    return ((): undefined => {
    void undefined;
    return ((): undefined => {
if (((): boolean => {
    const __sdf_local_655 = __sdf_i32(Number(__sdf_bytes_read(((): Uint8Array => {
    void undefined;
    return __sdf_local_292;
})(), ((): bigint => {
    const __sdf_local_653 = ((): bigint => {
    void undefined;
    return __sdf_local_300;
})();
    const __sdf_local_654 = ((): bigint => {
    void undefined;
    return 1n;
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_653), BigInt(__sdf_local_654), "-", 0n));
})())));
    const __sdf_local_656 = ((): number => {
    void undefined;
    return 13;
})();
    void undefined;
    return (__sdf_local_655 === __sdf_local_656);
})()) {
    void ((): bigint => {
    const __sdf_local_659 = ((): bigint => {
    const __sdf_local_657 = ((): bigint => {
    void undefined;
    return __sdf_local_300;
})();
    const __sdf_local_658 = ((): bigint => {
    void undefined;
    return 1n;
})();
    void undefined;
    return __sdf_u64(__sdf_integer_op(BigInt(__sdf_local_657), BigInt(__sdf_local_658), "-", 0n));
})();
    void undefined;
    __sdf_local_300 = __sdf_local_659;
    return __sdf_local_300;
})();
    return ((): undefined => {
    void undefined;
    return undefined;
})();
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
} else {
    return ((): undefined => {
    void undefined;
    return undefined;
})();
}
})();
})();
    const __sdf_local_303 = ((): __SdfMaybe<__sdf_public_type_690> => {
    const __sdf_match_583 = ((): __SdfOutcome<__sdf_public_type_690, string> => {
    void undefined;
    return __sdf_public_fn_699(((): string => {
    void undefined;
    return __sdf_local_291;
})(), ((): Uint8Array => {
    void undefined;
    return __sdf_local_292;
})(), ((): bigint => {
    void undefined;
    return __sdf_local_298;
})(), ((): bigint => {
    void undefined;
    return __sdf_local_300;
})());
})();
switch ((__sdf_match_583).sdf_tag) {
case 1: {
    const __sdf_local_301 = (__sdf_match_583).sdf_success;
    return ((): __SdfMaybe<__sdf_public_type_690> => {
    void undefined;
    return ({sdf_tag: 1, sdf_payload: ((): __sdf_public_type_690 => {
    void undefined;
    return __sdf_local_301;
})()} as __SdfMaybe<__sdf_public_type_690>);
})();
}
case 2: {
    const __sdf_local_302 = (__sdf_match_583).sdf_failure;
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_340, string> => {
    void undefined;
    return ({sdf_tag: 2, sdf_failure: ((): string => {
    void undefined;
    return __sdf_local_302;
})()} as __SdfOutcome<__sdf_public_type_340, string>);
})());
}
}
throw new TypeError("invalid match tag");
})();
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_340, string> => {
    void undefined;
    return ({sdf_tag: 1, sdf_success: ((): __sdf_public_type_340 => {
    void undefined;
    return ((): __sdf_public_type_340 => {
    const __sdf_local_304 = ((): __sdf_public_type_340 => {
    return __sdf_public_fn_378(__sdf_local_297, __sdf_local_303);
})();
    return ((): __sdf_public_type_340 => {
    const __sdf_local_662 = ((): __sdf_public_type_690 => {
    const __sdf_local_660 = ((): __sdf_public_type_340 => {
    void undefined;
    return __sdf_local_304;
})();
    void undefined;
    return (__sdf_nominal_unwrap_340(__sdf_local_660)).__sdf_field_341;
})();
    const __sdf_local_663 = ((): __SdfMaybe<__sdf_public_type_690> => {
    const __sdf_local_661 = ((): __sdf_public_type_340 => {
    void undefined;
    return __sdf_local_304;
})();
    void undefined;
    return __sdf_maybe_copy((__sdf_nominal_unwrap_340(__sdf_local_661)).__sdf_field_342, (__sdf_copy_0: __sdf_public_type_690): __sdf_public_type_690 => {
    return __sdf_copy_0;
});
})();
    void undefined;
    return __sdf_nominal_wrap_340({__sdf_field_341: __sdf_local_662, __sdf_field_342: __sdf_local_663});
})();
})();
})()} as __SdfOutcome<__sdf_public_type_340, string>);
})());
    } catch (transfer) {
        if (!(transfer instanceof __SdfLoopTransfer) || transfer.token !== __sdf_loop_token_625) throw transfer;
        if (!transfer.continuing) break;
    }
    }
    }
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_340, string> => {
    void undefined;
    return ({sdf_tag: 1, sdf_success: ((): __sdf_public_type_340 => {
    void undefined;
    return ((): __sdf_public_type_340 => {
    const __sdf_local_305 = ((): __sdf_public_type_340 => {
    const __sdf_arg_692_1 = ((): __SdfMaybe<__sdf_public_type_690> => {
    void undefined;
    return ({sdf_tag: 0} as __SdfMaybe<__sdf_public_type_690>);
})();
    return __sdf_public_fn_378(__sdf_p_287, __sdf_arg_692_1);
})();
    return ((): __sdf_public_type_340 => {
    const __sdf_local_666 = ((): __sdf_public_type_690 => {
    const __sdf_local_664 = ((): __sdf_public_type_340 => {
    void undefined;
    return __sdf_local_305;
})();
    void undefined;
    return (__sdf_nominal_unwrap_340(__sdf_local_664)).__sdf_field_341;
})();
    const __sdf_local_667 = ((): __SdfMaybe<__sdf_public_type_690> => {
    const __sdf_local_665 = ((): __sdf_public_type_340 => {
    void undefined;
    return __sdf_local_305;
})();
    void undefined;
    return __sdf_maybe_copy((__sdf_nominal_unwrap_340(__sdf_local_665)).__sdf_field_342, (__sdf_copy_0: __sdf_public_type_690): __sdf_public_type_690 => {
    return __sdf_copy_0;
});
})();
    void undefined;
    return __sdf_nominal_wrap_340({__sdf_field_341: __sdf_local_666, __sdf_field_342: __sdf_local_667});
})();
})();
})()} as __SdfOutcome<__sdf_public_type_340, string>);
})());
}
case 0: {
    {
    throw new __SdfFunctionReturn(__sdf_return_token, ((): __SdfOutcome<__sdf_public_type_340, string> => {
    void undefined;
    return ({sdf_tag: 1, sdf_success: ((): __sdf_public_type_340 => {
    void undefined;
    return ((): __sdf_public_type_340 => {
    const __sdf_local_306 = ((): __sdf_public_type_340 => {
    const __sdf_arg_747_1 = ((): __SdfMaybe<__sdf_public_type_690> => {
    void undefined;
    return ({sdf_tag: 0} as __SdfMaybe<__sdf_public_type_690>);
})();
    return __sdf_public_fn_378(__sdf_p_287, __sdf_arg_747_1);
})();
    return ((): __sdf_public_type_340 => {
    const __sdf_local_670 = ((): __sdf_public_type_690 => {
    const __sdf_local_668 = ((): __sdf_public_type_340 => {
    void undefined;
    return __sdf_local_306;
})();
    void undefined;
    return (__sdf_nominal_unwrap_340(__sdf_local_668)).__sdf_field_341;
})();
    const __sdf_local_671 = ((): __SdfMaybe<__sdf_public_type_690> => {
    const __sdf_local_669 = ((): __sdf_public_type_340 => {
    void undefined;
    return __sdf_local_306;
})();
    void undefined;
    return __sdf_maybe_copy((__sdf_nominal_unwrap_340(__sdf_local_669)).__sdf_field_342, (__sdf_copy_0: __sdf_public_type_690): __sdf_public_type_690 => {
    return __sdf_copy_0;
});
})();
    void undefined;
    return __sdf_nominal_wrap_340({__sdf_field_341: __sdf_local_670, __sdf_field_342: __sdf_local_671});
})();
})();
})()} as __SdfOutcome<__sdf_public_type_340, string>);
})());
    }
}
}
throw new TypeError("invalid match tag");
})();
    throw new Error("unreachable transfer");
    }
})();
    throw new Error("unreachable transfer");
    } catch (transfer) {
        if (transfer instanceof __SdfFunctionReturn && transfer.token === __sdf_return_token) return transfer.value as __SdfOutcome<__sdf_public_type_340, string>;
        throw transfer;
    }
  }
function __sdf_public_fn_378(__sdf_p_307: __sdf_public_type_690, __sdf_p_308: __SdfMaybe<__sdf_public_type_690>): __sdf_public_type_340 {
    let __sdf_local_309: __sdf_public_type_690 = undefined as unknown as __sdf_public_type_690;
    let __sdf_local_310: __SdfMaybe<__sdf_public_type_690> = ((): __SdfMaybe<__sdf_public_type_690> => {
    void undefined;
    return ({sdf_tag: 0} as __SdfMaybe<__sdf_public_type_690>);
})();
    void ((): __sdf_public_type_690 => {
    const __sdf_local_673 = ((): __sdf_public_type_690 => {
    void undefined;
    return ((): __sdf_public_type_690 => {
    void undefined;
    return __sdf_p_307;
})();
})();
    void undefined;
    __sdf_local_309 = __sdf_local_673;
    return __sdf_local_309;
})();
    void ((): __SdfMaybe<__sdf_public_type_690> => {
    const __sdf_local_674 = ((): __SdfMaybe<__sdf_public_type_690> => {
    void undefined;
    return ((): __SdfMaybe<__sdf_public_type_690> => {
    void undefined;
    return __sdf_maybe_copy(__sdf_p_308, (__sdf_copy_0: __sdf_public_type_690): __sdf_public_type_690 => {
    return __sdf_copy_0;
});
})();
})();
    void undefined;
    __sdf_local_310 = __sdf_local_674;
    return __sdf_local_310;
})();
    return ((): __sdf_public_type_340 => {
    const __sdf_local_675 = ((): __sdf_public_type_690 => {
    void undefined;
    return __sdf_local_309;
})();
    const __sdf_local_676 = ((): __SdfMaybe<__sdf_public_type_690> => {
    void undefined;
    return __sdf_local_310;
})();
    void undefined;
    return __sdf_nominal_wrap_340({__sdf_field_341: __sdf_local_675, __sdf_field_342: __sdf_local_676});
})();
  }
function __sdf_public_fn_678(__sdf_p_677: string): undefined {
    sdfValidateString(__sdf_p_677);
    console.log(__sdf_p_677);
    return undefined;
  }
function __sdf_public_fn_685(__sdf_p_679: string, __sdf_p_680: bigint): __SdfOutcome<Uint8Array, __sdf_public_type_7> {
    sdfValidateString(__sdf_p_679);
    __sdf_u64(__sdf_p_680);
    return __sdf_public_fn_16(__sdf_p_679, __sdf_p_680);
  }
function __sdf_public_fn_686(__sdf_p_681: Uint8Array, __sdf_p_682: bigint): __SdfOutcome<string, __sdf_public_type_7> {
    __sdf_u64(__sdf_p_682);
    return __sdf_public_fn_13(__sdf_p_681, __sdf_p_682);
  }
function __sdf_public_fn_687(__sdf_p_683: Uint8Array, __sdf_p_684: Uint8Array): Uint8Array {
    return __sdf_bytes_concat(__sdf_p_683, __sdf_p_684);
  }
function __sdf_public_fn_699(__sdf_p_738: string, __sdf_p_739: Uint8Array, __sdf_p_740: bigint, __sdf_p_741: bigint): __SdfOutcome<__sdf_public_type_690, string> {
    sdfValidateString(__sdf_p_738);
    __sdf_u64(__sdf_p_740);
    __sdf_u64(__sdf_p_741);
    return __sdf_public_in_result(__sdf_dependency_0.textLocation(__sdf_p_738, __sdf_public_bytes(__sdf_p_739), __sdf_p_740, __sdf_p_741), (value) => __sdf_public_in_690(value), (value) => __sdf_public_check(value, sdfValidateString));
  }

type __sdf_public_native_type_690 = __sdf_dependency_0.Location;
type __sdf_public_native_type_693 = __sdf_dependency_0.TextRange;
type __sdf_public_native_type_691 = __sdf_dependency_0.Position;
function __sdf_public_object(value: unknown): void {
  if (typeof value !== "object" || value === null) throw new __sdf_public_runtime.SdfTrap();
}
function __sdf_public_buffer(value: Uint8Array): Uint8Array {
  if (!(value instanceof Uint8Array)) throw new __sdf_public_runtime.SdfTrap();
  return value;
}
function __sdf_project_output<A,B>(slot: {value: A}, read: (value: A) => B, write: (value: B) => A): {value: B} {
  __sdf_public_object(slot);
  return { get value() { return read(slot.value); }, set value(value) { slot.value = write(value); } };
}
function __sdf_public_check<T>(value: T, validate: (value: T) => unknown): T {
  try { validate(value); } catch { throw new __sdf_public_runtime.SdfTrap(); }
  return value;
}
function __sdf_public_boolean(value: boolean): boolean {
  if (typeof value !== "boolean") throw new __sdf_public_runtime.SdfTrap();
  return value;
}
function __sdf_public_unit(value: undefined): undefined {
  if (value !== undefined) throw new __sdf_public_runtime.SdfTrap();
  return value;
}
function __sdf_public_bytes(value: Uint8Array): Uint8Array {
  if (!(value instanceof Uint8Array)) throw new __sdf_public_runtime.SdfTrap();
  return new Uint8Array(value);
}
function __sdf_public_sequence<A,B>(value: ReadonlyArray<A>, convert: (item: A) => B): ReadonlyArray<B> {
  if (!Array.isArray(value)) throw new __sdf_public_runtime.SdfTrap();
  return Array.from(value, convert);
}
function __sdf_public_in_maybe<A,B>(value: __sdf_public_runtime.SdfPresence<A>, convert: (item: A) => B): __SdfMaybe<B> {
  __sdf_public_object(value);
  switch (value.kind) {
    case "none": return {sdf_tag: 0};
    case "some": return {sdf_tag: 1, sdf_payload: convert(value.value)};
    default: throw new __sdf_public_runtime.SdfTrap();
  }
}
function __sdf_public_out_maybe<A,B>(value: __SdfMaybe<A>, convert: (item: A) => B): __sdf_public_runtime.SdfPresence<B> {
  return value.sdf_tag === 0 ? {kind: "none"} : {kind: "some", value: convert(value.sdf_payload)};
}
function __sdf_public_in_result<A,E,B,F>(value: __sdf_public_runtime.SdfResult<A,E>,
    success: (item: A) => B, failure: (item: E) => F): __SdfOutcome<B,F> {
  __sdf_public_object(value);
  switch (value.kind) {
    case "ok": return {sdf_tag: 1, sdf_success: success(value.value)};
    case "err": return {sdf_tag: 2, sdf_failure: failure(value.error)};
    default: throw new __sdf_public_runtime.SdfTrap();
  }
}
function __sdf_public_out_result<A,E,B,F>(value: __SdfOutcome<A,E>, success: (item: A) => B,
    failure: (item: E) => F): __sdf_public_runtime.SdfResult<B,F> {
  return value.sdf_tag === 1
    ? {kind: "ok", value: success(value.sdf_success)} : {kind: "err", error: failure(value.sdf_failure)};
}
export interface MessageArg {
readonly name: string;
readonly value: string;
}
function __sdf_public_in_311(value: MessageArg): __sdf_public_type_311 {
__sdf_public_object(value);
return __sdf_nominal_wrap_311({
__sdf_field_312: __sdf_public_check(value.name, sdfValidateString),
__sdf_field_313: __sdf_public_check(value.value, sdfValidateString),
});
}
function __sdf_public_out_311(value: __sdf_public_type_311): MessageArg {
const payload = __sdf_nominal_unwrap_311(value);
return {
name: payload.__sdf_field_312,
value: payload.__sdf_field_313,
};
}
export interface Message {
readonly fallback: string;
readonly key: __sdf_public_runtime.SdfPresence<string>;
readonly arguments: ReadonlyArray<MessageArg>;
}
function __sdf_public_in_314(value: Message): __sdf_public_type_314 {
__sdf_public_object(value);
return __sdf_nominal_wrap_314({
__sdf_field_315: __sdf_public_check(value.fallback, sdfValidateString),
__sdf_field_316: __sdf_public_in_maybe(value.key, (value) => __sdf_public_check(value, sdfValidateString)),
__sdf_field_317: __sdf_public_sequence(value.arguments, (value) => __sdf_public_in_311(value)),
});
}
function __sdf_public_out_314(value: __sdf_public_type_314): Message {
const payload = __sdf_nominal_unwrap_314(value);
return {
fallback: payload.__sdf_field_315,
key: __sdf_public_out_maybe(payload.__sdf_field_316, (value) => value),
arguments: __sdf_public_sequence(payload.__sdf_field_317, (value) => __sdf_public_out_311(value)),
};
}
export interface Label {
readonly location: __sdf_public_native_type_690;
readonly message: __sdf_public_runtime.SdfPresence<Message>;
}
function __sdf_public_in_318(value: Label): __sdf_public_type_318 {
__sdf_public_object(value);
return __sdf_nominal_wrap_318({
__sdf_field_319: __sdf_public_in_690(value.location),
__sdf_field_320: __sdf_public_in_maybe(value.message, (value) => __sdf_public_in_314(value)),
});
}
function __sdf_public_out_318(value: __sdf_public_type_318): Label {
const payload = __sdf_nominal_unwrap_318(value);
return {
location: __sdf_public_out_690(payload.__sdf_field_319),
message: __sdf_public_out_maybe(payload.__sdf_field_320, (value) => __sdf_public_out_314(value)),
};
}
export interface TextEdit {
readonly location: __sdf_public_native_type_690;
readonly replacement: string;
}
function __sdf_public_in_321(value: TextEdit): __sdf_public_type_321 {
__sdf_public_object(value);
return __sdf_nominal_wrap_321({
__sdf_field_322: __sdf_public_in_690(value.location),
__sdf_field_323: __sdf_public_check(value.replacement, sdfValidateString),
});
}
function __sdf_public_out_321(value: __sdf_public_type_321): TextEdit {
const payload = __sdf_nominal_unwrap_321(value);
return {
location: __sdf_public_out_690(payload.__sdf_field_322),
replacement: payload.__sdf_field_323,
};
}
export interface SuggestedFix {
readonly message: Message;
readonly edits: ReadonlyArray<TextEdit>;
}
function __sdf_public_in_324(value: SuggestedFix): __sdf_public_type_324 {
__sdf_public_object(value);
return __sdf_nominal_wrap_324({
__sdf_field_325: __sdf_public_in_314(value.message),
__sdf_field_326: __sdf_public_sequence(value.edits, (value) => __sdf_public_in_321(value)),
});
}
function __sdf_public_out_324(value: __sdf_public_type_324): SuggestedFix {
const payload = __sdf_nominal_unwrap_324(value);
return {
message: __sdf_public_out_314(payload.__sdf_field_325),
edits: __sdf_public_sequence(payload.__sdf_field_326, (value) => __sdf_public_out_321(value)),
};
}
export interface Diagnostic {
readonly severity: string;
readonly code: __sdf_public_runtime.SdfPresence<string>;
readonly message: Message;
readonly primary: __sdf_public_runtime.SdfPresence<__sdf_public_native_type_690>;
readonly labels: ReadonlyArray<Label>;
readonly notes: ReadonlyArray<Message>;
readonly fixes: ReadonlyArray<SuggestedFix>;
}
function __sdf_public_in_327(value: Diagnostic): __sdf_public_type_327 {
__sdf_public_object(value);
return __sdf_nominal_wrap_327({
__sdf_field_328: __sdf_public_check(value.severity, sdfValidateString),
__sdf_field_329: __sdf_public_in_maybe(value.code, (value) => __sdf_public_check(value, sdfValidateString)),
__sdf_field_330: __sdf_public_in_314(value.message),
__sdf_field_331: __sdf_public_in_maybe(value.primary, (value) => __sdf_public_in_690(value)),
__sdf_field_332: __sdf_public_sequence(value.labels, (value) => __sdf_public_in_318(value)),
__sdf_field_333: __sdf_public_sequence(value.notes, (value) => __sdf_public_in_314(value)),
__sdf_field_334: __sdf_public_sequence(value.fixes, (value) => __sdf_public_in_324(value)),
});
}
function __sdf_public_out_327(value: __sdf_public_type_327): Diagnostic {
const payload = __sdf_nominal_unwrap_327(value);
return {
severity: payload.__sdf_field_328,
code: __sdf_public_out_maybe(payload.__sdf_field_329, (value) => value),
message: __sdf_public_out_314(payload.__sdf_field_330),
primary: __sdf_public_out_maybe(payload.__sdf_field_331, (value) => __sdf_public_out_690(value)),
labels: __sdf_public_sequence(payload.__sdf_field_332, (value) => __sdf_public_out_318(value)),
notes: __sdf_public_sequence(payload.__sdf_field_333, (value) => __sdf_public_out_314(value)),
fixes: __sdf_public_sequence(payload.__sdf_field_334, (value) => __sdf_public_out_324(value)),
};
}
export interface DiagnosticSet {
readonly diagnostics: ReadonlyArray<Diagnostic>;
}
function __sdf_public_in_335(value: DiagnosticSet): __sdf_public_type_335 {
__sdf_public_object(value);
return __sdf_nominal_wrap_335({
__sdf_field_336: __sdf_public_sequence(value.diagnostics, (value) => __sdf_public_in_327(value)),
});
}
function __sdf_public_out_335(value: __sdf_public_type_335): DiagnosticSet {
const payload = __sdf_nominal_unwrap_335(value);
return {
diagnostics: __sdf_public_sequence(payload.__sdf_field_336, (value) => __sdf_public_out_327(value)),
};
}
export interface SourceSnapshot {
readonly source: string;
readonly input: Uint8Array;
}
function __sdf_public_in_337(value: SourceSnapshot): __sdf_public_type_337 {
__sdf_public_object(value);
return __sdf_nominal_wrap_337({
__sdf_field_338: __sdf_public_check(value.source, sdfValidateString),
__sdf_field_339: __sdf_public_bytes(value.input),
});
}
function __sdf_public_out_337(value: __sdf_public_type_337): SourceSnapshot {
const payload = __sdf_nominal_unwrap_337(value);
return {
source: payload.__sdf_field_338,
input: __sdf_public_bytes(payload.__sdf_field_339),
};
}
export function makeMessageArg(arg_237: string, arg_238: string): MessageArg { return __sdf_public_out_311(__sdf_public_fn_360(__sdf_public_check(arg_237, sdfValidateString), __sdf_public_check(arg_238, sdfValidateString))); }
export function makeMessage(arg_239: string, arg_240: __sdf_public_runtime.SdfPresence<string>, arg_241: ReadonlyArray<MessageArg>): Message { return __sdf_public_out_314(__sdf_public_fn_361(__sdf_public_check(arg_239, sdfValidateString), __sdf_public_in_maybe(arg_240, (value) => __sdf_public_check(value, sdfValidateString)), __sdf_public_sequence(arg_241, (value) => __sdf_public_in_311(value)))); }
export function makeLabel(arg_242: __sdf_public_native_type_690, arg_243: __sdf_public_runtime.SdfPresence<Message>): Label { return __sdf_public_out_318(__sdf_public_fn_362(__sdf_public_in_690(arg_242), __sdf_public_in_maybe(arg_243, (value) => __sdf_public_in_314(value)))); }
export function makeTextEdit(arg_244: __sdf_public_native_type_690, arg_245: string): TextEdit { return __sdf_public_out_321(__sdf_public_fn_363(__sdf_public_in_690(arg_244), __sdf_public_check(arg_245, sdfValidateString))); }
export function makeSuggestedFix(arg_246: Message, arg_247: ReadonlyArray<TextEdit>): SuggestedFix { return __sdf_public_out_324(__sdf_public_fn_364(__sdf_public_in_314(arg_246), __sdf_public_sequence(arg_247, (value) => __sdf_public_in_321(value)))); }
export function makeDiagnostic(arg_248: string, arg_249: __sdf_public_runtime.SdfPresence<string>, arg_250: Message, arg_251: __sdf_public_runtime.SdfPresence<__sdf_public_native_type_690>, arg_252: ReadonlyArray<Label>, arg_253: ReadonlyArray<Message>, arg_254: ReadonlyArray<SuggestedFix>): Diagnostic { return __sdf_public_out_327(__sdf_public_fn_365(__sdf_public_check(arg_248, sdfValidateString), __sdf_public_in_maybe(arg_249, (value) => __sdf_public_check(value, sdfValidateString)), __sdf_public_in_314(arg_250), __sdf_public_in_maybe(arg_251, (value) => __sdf_public_in_690(value)), __sdf_public_sequence(arg_252, (value) => __sdf_public_in_318(value)), __sdf_public_sequence(arg_253, (value) => __sdf_public_in_314(value)), __sdf_public_sequence(arg_254, (value) => __sdf_public_in_324(value)))); }
export function makeDiagnosticSet(arg_255: ReadonlyArray<Diagnostic>): DiagnosticSet { return __sdf_public_out_335(__sdf_public_fn_366(__sdf_public_sequence(arg_255, (value) => __sdf_public_in_327(value)))); }
export function makeSourceSnapshot(arg_256: string, arg_257: Uint8Array): SourceSnapshot { return __sdf_public_out_337(__sdf_public_fn_367(__sdf_public_check(arg_256, sdfValidateString), __sdf_public_bytes(arg_257))); }
export function renderHuman(arg_278: DiagnosticSet, arg_279: ReadonlyArray<SourceSnapshot>): __sdf_public_runtime.SdfResult<string, string> { return __sdf_public_out_result(__sdf_public_fn_374(__sdf_public_in_335(arg_278), __sdf_public_sequence(arg_279, (value) => __sdf_public_in_337(value))), (value) => value, (value) => value); }
export function renderJson(arg_282: DiagnosticSet, arg_283: ReadonlyArray<SourceSnapshot>): __sdf_public_runtime.SdfResult<string, string> { return __sdf_public_out_result(__sdf_public_fn_375(__sdf_public_in_335(arg_282), __sdf_public_sequence(arg_283, (value) => __sdf_public_in_337(value))), (value) => value, (value) => value); }
export function writeConsole(arg_286: string): undefined { return __sdf_public_fn_376(__sdf_public_check(arg_286, sdfValidateString)); }
