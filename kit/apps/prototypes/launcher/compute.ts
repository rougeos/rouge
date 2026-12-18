// The launcher's answers that are computed, not found (T143): arithmetic ("12*(3+4)", "2^10",
// "15% of 80") and unit conversion ("10 km in mi", "72 f", "3 cups to ml"). A pure function of
// the text, a few microseconds, so it is part of the first picture of every keystroke. Numbers
// are formatted here (not with Intl), so the same text shows on every runtime.

//
// Types.
//

export interface Computed {
  readonly kind: "calculation" | "conversion";
  /** The answer, as shown and copied ("413", "6.214 mi"). */
  readonly result: string;
  /** What was understood, in words ("12 × (3 + 4)", "10 kilometers in miles"). */
  readonly expression: string;
}

interface Unit {
  readonly names: readonly string[];
  readonly singular: string;
  readonly plural: string;
  readonly symbol: string;
  readonly dimension: "length" | "mass" | "volume" | "temperature" | "data" | "time" | "speed";
  /** To the dimension's base unit (meters, grams, liters, bytes, seconds, meters a second); not for temperature. */
  readonly factor: number;
  /** Where a conversion goes when no unit is named after it. */
  readonly to: string;
}

//
// Constants.
//

const UNITS: readonly Unit[] = [
  { names: ["mm", "millimeter", "millimeters", "millimetre", "millimetres"], singular: "millimeter", plural: "millimeters", symbol: "mm", dimension: "length", factor: 0.001, to: "in" },
  { names: ["cm", "centimeter", "centimeters", "centimetre", "centimetres"], singular: "centimeter", plural: "centimeters", symbol: "cm", dimension: "length", factor: 0.01, to: "in" },
  { names: ["m", "meter", "meters", "metre", "metres"], singular: "meter", plural: "meters", symbol: "m", dimension: "length", factor: 1, to: "ft" },
  { names: ["km", "kilometer", "kilometers", "kilometre", "kilometres"], singular: "kilometer", plural: "kilometers", symbol: "km", dimension: "length", factor: 1000, to: "mi" },
  { names: ["in", "inch", "inches", "\""], singular: "inch", plural: "inches", symbol: "in", dimension: "length", factor: 0.0254, to: "cm" },
  { names: ["ft", "foot", "feet", "'"], singular: "foot", plural: "feet", symbol: "ft", dimension: "length", factor: 0.3048, to: "m" },
  { names: ["yd", "yard", "yards"], singular: "yard", plural: "yards", symbol: "yd", dimension: "length", factor: 0.9144, to: "m" },
  { names: ["mi", "mile", "miles"], singular: "mile", plural: "miles", symbol: "mi", dimension: "length", factor: 1609.344, to: "km" },
  { names: ["g", "gram", "grams"], singular: "gram", plural: "grams", symbol: "g", dimension: "mass", factor: 1, to: "oz" },
  { names: ["kg", "kilogram", "kilograms", "kilo", "kilos"], singular: "kilogram", plural: "kilograms", symbol: "kg", dimension: "mass", factor: 1000, to: "lb" },
  { names: ["oz", "ounce", "ounces"], singular: "ounce", plural: "ounces", symbol: "oz", dimension: "mass", factor: 28.349523125, to: "g" },
  { names: ["lb", "lbs", "pound", "pounds"], singular: "pound", plural: "pounds", symbol: "lb", dimension: "mass", factor: 453.59237, to: "kg" },
  { names: ["ml", "milliliter", "milliliters", "millilitre", "millilitres"], singular: "milliliter", plural: "milliliters", symbol: "ml", dimension: "volume", factor: 0.001, to: "floz" },
  { names: ["l", "liter", "liters", "litre", "litres"], singular: "liter", plural: "liters", symbol: "l", dimension: "volume", factor: 1, to: "gal" },
  { names: ["floz", "fl oz", "fluid ounce", "fluid ounces"], singular: "fluid ounce", plural: "fluid ounces", symbol: "fl oz", dimension: "volume", factor: 0.0295735295625, to: "ml" },
  { names: ["cup", "cups"], singular: "cup", plural: "cups", symbol: "cups", dimension: "volume", factor: 0.2365882365, to: "ml" },
  { names: ["gal", "gallon", "gallons"], singular: "gallon", plural: "gallons", symbol: "gal", dimension: "volume", factor: 3.785411784, to: "l" },
  { names: ["c", "°c", "celsius", "degrees celsius"], singular: "degree Celsius", plural: "degrees Celsius", symbol: "°C", dimension: "temperature", factor: 0, to: "f" },
  { names: ["f", "°f", "fahrenheit", "degrees fahrenheit"], singular: "degree Fahrenheit", plural: "degrees Fahrenheit", symbol: "°F", dimension: "temperature", factor: 0, to: "c" },
  { names: ["k", "kelvin", "kelvins"], singular: "kelvin", plural: "kelvins", symbol: "K", dimension: "temperature", factor: 0, to: "c" },
  { names: ["b", "byte", "bytes"], singular: "byte", plural: "bytes", symbol: "B", dimension: "data", factor: 1, to: "kb" },
  { names: ["kb", "kilobyte", "kilobytes"], singular: "kilobyte", plural: "kilobytes", symbol: "KB", dimension: "data", factor: 1e3, to: "b" },
  { names: ["mb", "megabyte", "megabytes"], singular: "megabyte", plural: "megabytes", symbol: "MB", dimension: "data", factor: 1e6, to: "kb" },
  { names: ["gb", "gigabyte", "gigabytes"], singular: "gigabyte", plural: "gigabytes", symbol: "GB", dimension: "data", factor: 1e9, to: "mb" },
  { names: ["tb", "terabyte", "terabytes"], singular: "terabyte", plural: "terabytes", symbol: "TB", dimension: "data", factor: 1e12, to: "gb" },
  { names: ["gib", "gibibyte", "gibibytes"], singular: "gibibyte", plural: "gibibytes", symbol: "GiB", dimension: "data", factor: 2 ** 30, to: "gb" },
  { names: ["s", "sec", "secs", "second", "seconds"], singular: "second", plural: "seconds", symbol: "s", dimension: "time", factor: 1, to: "min" },
  { names: ["min", "mins", "minute", "minutes"], singular: "minute", plural: "minutes", symbol: "min", dimension: "time", factor: 60, to: "s" },
  { names: ["h", "hr", "hrs", "hour", "hours"], singular: "hour", plural: "hours", symbol: "h", dimension: "time", factor: 3600, to: "min" },
  { names: ["d", "day", "days"], singular: "day", plural: "days", symbol: "days", dimension: "time", factor: 86400, to: "h" },
  { names: ["wk", "week", "weeks"], singular: "week", plural: "weeks", symbol: "weeks", dimension: "time", factor: 604800, to: "days" },
  { names: ["kph", "km/h", "kmh"], singular: "kilometer per hour", plural: "kilometers per hour", symbol: "km/h", dimension: "speed", factor: 1 / 3.6, to: "mph" },
  { names: ["mph"], singular: "mile per hour", plural: "miles per hour", symbol: "mph", dimension: "speed", factor: 0.44704, to: "km/h" },
];

const BY_NAME = new Map<string, Unit>(UNITS.flatMap((u) => u.names.map((n) => [n, u] as [string, Unit])));

const CONVERSION = /^(-?\d+(?:\.\d+)?|-?\.\d+)\s*([a-z°"'/ ]+?)(?:\s+(?:to|in|as|into|=)\s+([a-z°/ ]+))?\s*$/;

//
// Formatting.
//

/** At most 10 significant digits, no trailing zeros, thousands grouped with commas. */
export function formatNumber(n: number): string {
  if (!Number.isFinite(n)) {
    return n > 0 ? "∞" : n < 0 ? "-∞" : "Not a number";
  }
  if (n !== 0 && (Math.abs(n) >= 1e15 || Math.abs(n) < 1e-6)) {
    return n.toExponential(6).replace(/\.?0+e/, "e");
  }
  const fixed = Number(n.toPrecision(10));
  const [whole, part] = Math.abs(fixed).toFixed(Math.max(0, 10 - Math.floor(Math.log10(Math.abs(fixed) || 1)) - 1)).split(".");
  const grouped = whole!.replace(/\B(?=(\d{3})+(?!\d))/g, ",");
  const decimals = (part ?? "").replace(/0+$/, "");
  return `${fixed < 0 ? "-" : ""}${grouped}${decimals ? `.${decimals}` : ""}`;
}

//
// Arithmetic: a recursive descent over + - * / ^ %, parentheses, a unary minus, "of" after a percent.
//

type Token = { readonly t: "num"; readonly v: number } | { readonly t: "op"; readonly v: string };

function tokens(text: string): Token[] | undefined {
  const out: Token[] = [];
  const s = text.replace(/×|x(?=\s*[\d(.])/g, "*").replace(/÷/g, "/").replace(/\bof\b/g, "of");
  let i = 0;
  while (i < s.length) {
    const c = s[i]!;
    if (c === " " || c === ",") {
      i += 1;
    } else if (/[\d.]/.test(c)) {
      const m = /^\d*\.?\d+(?:e[+-]?\d+)?|^\d+\.?/.exec(s.slice(i))!;
      out.push({ t: "num", v: Number(m[0]) });
      i += m[0].length;
    } else if ("+-*/^%()".includes(c)) {
      out.push({ t: "op", v: c });
      i += 1;
    } else if (s.startsWith("of", i)) {
      out.push({ t: "op", v: "of" });
      i += 2;
    } else if (s.startsWith("pi", i)) {
      out.push({ t: "num", v: Math.PI });
      i += 2;
    } else {
      return undefined;
    }
  }
  return out;
}

function evaluate(ts: Token[]): number | undefined {
  let i = 0;
  const peek = () => ts[i];
  const isOp = (v: string) => peek()?.t === "op" && peek()!.v === v;
  const sum = (): number | undefined => {
    let a = product();
    while (a !== undefined && (isOp("+") || isOp("-"))) {
      const op = ts[i++]!.v;
      const b = product();
      a = b === undefined ? undefined : op === "+" ? a + b : a - b;
    }
    return a;
  };
  const product = (): number | undefined => {
    let a = power();
    while (a !== undefined && (isOp("*") || isOp("/") || isOp("of"))) {
      const op = ts[i++]!.v;
      const b = power();
      a = b === undefined ? undefined : op === "/" ? a / b : a * b;
    }
    return a;
  };
  const power = (): number | undefined => {
    const a = unary();
    if (a !== undefined && isOp("^")) {
      i += 1;
      const b = power();
      return b === undefined ? undefined : a ** b;
    }
    return a;
  };
  const unary = (): number | undefined => {
    if (isOp("-")) {
      i += 1;
      const a = unary();
      return a === undefined ? undefined : -a;
    }
    const a = atom();
    if (a !== undefined && isOp("%")) {
      i += 1;
      return a / 100;
    }
    return a;
  };
  const atom = (): number | undefined => {
    const tok = peek();
    if (tok?.t === "num") {
      i += 1;
      return tok.v;
    }
    if (isOp("(")) {
      i += 1;
      const a = sum();
      // A closing parenthesis may be left out at the end, as it is while it is being typed.
      if (isOp(")")) {
        i += 1;
      } else if (i < ts.length) {
        return undefined;
      }
      return a;
    }
    return undefined;
  };
  const value = sum();
  return i === ts.length ? value : undefined;
}

/** How the expression reads: the operators spaced, the multiplication sign as ×. */
const readable = (text: string) => text.trim()
  .replace(/\s+/g, "")
  .replace(/\*|x(?=[\d(.])/g, " × ").replace(/\//g, " ÷ ").replace(/(?<=[\d)%])([+-])/g, " $1 ").replace(/\^/g, " ^ ").replace(/of/g, " of ")
  .replace(/\s+/g, " ").trim();

function arithmetic(text: string): Computed | undefined {
  const ts = tokens(text);
  // A calculation needs an operator between two numbers: "12" alone, or "-5", is not one.
  if (!ts || ts.filter((t) => t.t === "num").length < 2 || !ts.some((t) => t.t === "op" && t.v !== "(" && t.v !== ")")) {
    return undefined;
  }
  const v = evaluate(ts);
  return v === undefined || Number.isNaN(v) ? undefined : { kind: "calculation", result: formatNumber(v), expression: readable(text) };
}

//
// Conversion.
//

function convert(v: number, from: Unit, to: Unit): number {
  if (from.dimension !== "temperature") {
    return (v * from.factor) / to.factor;
  }
  const c = from.symbol === "°C" ? v : from.symbol === "°F" ? ((v - 32) * 5) / 9 : v - 273.15;
  return to.symbol === "°C" ? c : to.symbol === "°F" ? (c * 9) / 5 + 32 : c + 273.15;
}

function conversion(text: string): Computed | undefined {
  const m = CONVERSION.exec(text);
  if (!m) {
    return undefined;
  }
  const from = BY_NAME.get(m[2]!.trim());
  const to = m[3] ? BY_NAME.get(m[3].trim()) : from && BY_NAME.get(from.to);
  if (!from || !to || from.dimension !== to.dimension || from === to) {
    return undefined;
  }
  const v = Number(m[1]);
  const r = convert(v, from, to);
  const word = (u: Unit, n: number) => (Math.abs(n) === 1 ? u.singular : u.plural);
  const shown = Number(r.toPrecision(4));
  return { kind: "conversion", result: `${formatNumber(shown)} ${to.symbol}`, expression: `${formatNumber(v)} ${word(from, v)} in ${to.plural}` };
}

/** The computed answer for a query, or undefined when it is not a calculation or a conversion. */
export function compute(query: string): Computed | undefined {
  const text = query.trim().toLowerCase().replace(/^=\s*/, "");
  if (text === "" || !/\d/.test(text)) {
    return undefined;
  }
  return conversion(text) ?? arithmetic(text);
}
