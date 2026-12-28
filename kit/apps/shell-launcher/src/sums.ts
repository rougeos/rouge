// The answer to a sum or a unit conversion typed in the launcher (T143): "12*7", "(3+4)/2",
// "15% of 80", "200 + 10%", "5 km in miles", "72 f in c". A pure function of the text and the
// language, so it is in the same picture as the letter that was typed. No network (so no currencies)
// and no `eval`: the text is read by hand. Bounds on its length, on the depth of brackets and on the
// size of a power keep any text from holding up the desktop.
//
// An answer is only given to what is a sum or a conversion. A bare number, a name with a digit, a date
// or a telephone number gives none.
//
// Numbers are written as the person's language writes them ("1,5" in German), and read the same way.
// Rounding: a sum is shown to 12 significant digits and a conversion to 6, neither ever cutting a
// digit before the decimal sign; so 0.1+0.2 shows 0.3.

//
// Types.
//

export interface Answer {
  readonly kind: "sum" | "conversion";
  /** The text that was answered. */
  readonly asked: string;
  /** As it is shown: "1,234.5", "3.10686 mi". */
  readonly shown: string;
  /** As it is copied: the same, with no sign between thousands. */
  readonly copied: string;
}

type Dimension = "length" | "mass" | "temperature" | "volume" | "area" | "speed" | "time" | "data" | "angle";

interface Unit {
  readonly dimension: Dimension;
  readonly symbol: string;
  /** To the dimension's own unit: value × factor + offset. */
  readonly factor: number;
  readonly offset: number;
}

type Token =
  | { readonly kind: "number"; readonly value: number }
  | { readonly kind: "sign"; readonly sign: string }
  | { readonly kind: "word"; readonly word: string };

interface Value {
  readonly number: number;
  /** A percent that nothing has been done to: added or taken from a number, it is that part of it. */
  readonly isPercent: boolean;
}

//
// Constants.
//

const LONGEST = 100;
const DEEPEST = 32;
const BIGGEST_POWER = 1000;

/** [dimension, symbol, factor, names, offset]. The first name is the symbol's own. */
const UNITS: readonly (readonly [Dimension, string, number, string, number?])[] = [
  ["length", "mm", 0.001, "mm millimeter millimeters millimetre millimetres"],
  ["length", "cm", 0.01, "cm centimeter centimeters centimetre centimetres"],
  ["length", "m", 1, "m meter meters metre metres"],
  ["length", "km", 1000, "km kilometer kilometers kilometre kilometres"],
  ["length", "in", 0.0254, "in inch inches"],
  ["length", "ft", 0.3048, "ft foot feet"],
  ["length", "yd", 0.9144, "yd yard yards"],
  ["length", "mi", 1609.344, "mi mile miles"],
  ["length", "nmi", 1852, "nmi nautical_mile nautical_miles"],
  ["mass", "mg", 0.000001, "mg milligram milligrams"],
  ["mass", "g", 0.001, "g gram grams"],
  ["mass", "kg", 1, "kg kilogram kilograms kilo kilos"],
  ["mass", "t", 1000, "t tonne tonnes"],
  ["mass", "oz", 0.028349523125, "oz ounce ounces"],
  ["mass", "lb", 0.45359237, "lb lbs pound pounds"],
  ["mass", "st", 6.35029318, "st stone stones"],
  ["temperature", "°C", 1, "°c c celsius degrees_celsius", 273.15],
  ["temperature", "°F", 5 / 9, "°f f fahrenheit degrees_fahrenheit", 273.15 - (32 * 5) / 9],
  ["temperature", "K", 1, "k kelvin kelvins"],
  ["volume", "ml", 0.001, "ml milliliter milliliters millilitre millilitres"],
  ["volume", "cl", 0.01, "cl centiliter centiliters"],
  ["volume", "dl", 0.1, "dl deciliter deciliters"],
  ["volume", "l", 1, "l liter liters litre litres"],
  ["volume", "tsp", 0.00492892159375, "tsp teaspoon teaspoons"],
  ["volume", "tbsp", 0.01478676478125, "tbsp tablespoon tablespoons"],
  ["volume", "fl oz", 0.0295735295625, "floz fl_oz fluid_ounce fluid_ounces"],
  ["volume", "cups", 0.2365882365, "cup cups"],
  ["volume", "pt", 0.473176473, "pt pint pints"],
  ["volume", "qt", 0.946352946, "qt quart quarts"],
  ["volume", "gal", 3.785411784, "gal gallon gallons"],
  ["area", "mm²", 0.000001, "mm² mm2"],
  ["area", "cm²", 0.0001, "cm² cm2"],
  ["area", "m²", 1, "m² m2 sqm square_meter square_meters square_metre square_metres"],
  ["area", "km²", 1000000, "km² km2 square_kilometer square_kilometers"],
  ["area", "in²", 0.00064516, "in² in2 sqin square_inch square_inches"],
  ["area", "ft²", 0.09290304, "ft² ft2 sqft square_foot square_feet"],
  ["area", "mi²", 2589988.110336, "mi² mi2 square_mile square_miles"],
  ["area", "ha", 10000, "ha hectare hectares"],
  ["area", "ac", 4046.8564224, "ac acre acres"],
  ["speed", "m/s", 1, "m/s"],
  ["speed", "km/h", 1 / 3.6, "km/h kmh kph"],
  ["speed", "mph", 0.44704, "mph miles_per_hour"],
  ["speed", "kn", 1852 / 3600, "kn knot knots"],
  ["time", "ms", 0.001, "ms millisecond milliseconds"],
  ["time", "s", 1, "s sec secs second seconds"],
  ["time", "min", 60, "min mins minute minutes"],
  ["time", "h", 3600, "h hr hrs hour hours"],
  ["time", "d", 86400, "d day days"],
  ["time", "weeks", 604800, "wk week weeks"],
  ["data", "B", 1, "b byte bytes"],
  ["data", "kB", 1e3, "kb kilobyte kilobytes"],
  ["data", "MB", 1e6, "mb megabyte megabytes"],
  ["data", "GB", 1e9, "gb gigabyte gigabytes"],
  ["data", "TB", 1e12, "tb terabyte terabytes"],
  ["data", "PB", 1e15, "pb petabyte petabytes"],
  ["data", "KiB", 2 ** 10, "kib kibibyte kibibytes"],
  ["data", "MiB", 2 ** 20, "mib mebibyte mebibytes"],
  ["data", "GiB", 2 ** 30, "gib gibibyte gibibytes"],
  ["data", "TiB", 2 ** 40, "tib tebibyte tebibytes"],
  ["data", "PiB", 2 ** 50, "pib pebibyte pebibytes"],
  ["angle", "°", Math.PI / 180, "° deg degree degrees"],
  ["angle", "rad", 1, "rad radian radians"],
  ["angle", "grad", Math.PI / 200, "grad gradian gradians"],
  ["angle", "turns", 2 * Math.PI, "turn turns"],
];

const BY_NAME = new Map<string, Unit>(
  UNITS.flatMap(([dimension, symbol, factor, names, offset = 0]) =>
    names.split(" ").map(name => [name.replaceAll("_", " "), { dimension, symbol, factor, offset }] as const),
  ),
);

/** A capital before a small "b" is bits ("Mb"), which are not read: better no answer than one eight times off. */
const BITS = /^[KMGTP]i?b$/;

/** The words for "of" and "in" of the languages we ship, beside English's, which work in every one. */
const OF: Readonly<Record<string, string>> = { en: "of", de: "von", es: "de", fr: "de", it: "di", pt: "de" };
const IN: Readonly<Record<string, string>> = { en: "in to as into", de: "nach zu als", es: "en a", fr: "en vers", it: "in", pt: "em para" };

/** Looks like a date or a telephone number, though it could be read as a sum. */
const NOT_A_SUM = /^(\d{4}([-/])\d\d?\2\d\d?|\d\d?([-/])\d\d?\3(\d\d){1,2}|(19|20)\d\d-\d\d?|(\d{3}-){1,2}\d{4})$/;

const made = new Map<string, Intl.NumberFormat>();

//
// Numbers.
//

function formatter(language: string, options: Intl.NumberFormatOptions): Intl.NumberFormat {
  const key = `${language} ${JSON.stringify(options)}`;
  let format = made.get(key);
  if (!format) {
    format = new Intl.NumberFormat(language, options);
    made.set(key, format);
  }
  return format;
}

/** A number as `language` writes it, with the sign between thousands or not. */
function write(number: number, digits: number, language: string, isGrouped: boolean): string {
  const size = Math.abs(number);
  if (size >= 1e15 || (size < 1e-9 && size > 0)) {
    return formatter(language, { notation: "scientific", maximumSignificantDigits: digits }).format(number);
  }
  const whole = size < 1 ? 0 : Math.floor(Math.log10(size)) + 1;
  // (-0 is shown as 0.)
  return formatter(language, { maximumSignificantDigits: Math.max(digits, whole), useGrouping: isGrouped }).format(number || 0);
}

/** Where a sum of two nearly undoes itself, what is left is the rounding's, not the answer. */
const settle = (result: number, a: number, b: number): number => (Math.abs(result) < 1e-12 * Math.max(Math.abs(a), Math.abs(b)) ? 0 : result);

//
// Reading.
//

/** The text in pieces; undefined if any of it cannot be read. */
function read(text: string, language: string): readonly Token[] | undefined {
  const parts = formatter(language, {}).formatToParts(1234567.5);
  const group = parts.find(part => part.type === "group")?.value ?? ",";
  const decimal = parts.find(part => part.type === "decimal")?.value ?? ".";
  const escape = (sign: string) => (/\s/.test(sign) ? "[ \\u00a0\\u202f]" : `\\${sign}`);
  const number = new RegExp(`(?:\\d{1,3}(?:${escape(group)}\\d{3}(?!\\d))+|\\d+)(?:\\${decimal}\\d+)?|\\${decimal}\\d+`, "y");
  const word = /[\p{L}°µ][\p{L}°µ²³]*(?:\/\p{L}+)?[23]?/uy;
  const tokens: Token[] = [];
  let at = 0;
  while (at < text.length) {
    const c = text[at]!;
    number.lastIndex = word.lastIndex = at;
    const digits = number.exec(text)?.[0];
    const letters = digits === undefined ? word.exec(text)?.[0] : undefined;
    if (digits !== undefined) {
      // "007" and "0151" are a code or a telephone number.
      if (/^0\d/.test(digits)) {
        return undefined;
      }
      const plain = digits.replace(new RegExp(escape(group), "g"), "").replace(decimal, ".");
      tokens.push({ kind: "number", value: Number(plain) });
      at += digits.length;
    } else if (letters !== undefined) {
      tokens.push({ kind: "word", word: letters });
      at += letters.length;
    } else if ("+-*/^%()".includes(c)) {
      tokens.push({ kind: "sign", sign: c });
      at += 1;
    } else if (/\s/.test(c)) {
      at += 1;
    } else {
      return undefined;
    }
  }
  return tokens;
}

/** The value of a sum, and whether anything was done in it; undefined if it is not one. */
function work(tokens: readonly Token[], ofWords: ReadonlySet<string>): { readonly value: number; readonly isWorked: boolean } | undefined {
  let at = 0;
  let depth = 0;
  let isWorked = false;
  let isBroken = false;
  const fail = (): Value => {
    isBroken = true;
    return { number: 0, isPercent: false };
  };
  const take = (...signs: string[]): string | undefined => {
    const token = tokens[at];
    const sign = token?.kind === "sign" ? token.sign : token?.kind === "word" && ofWords.has(token.word.toLowerCase()) ? "of" : undefined;
    if (sign === undefined || !signs.includes(sign)) {
      return undefined;
    }
    at += 1;
    return sign;
  };

  const sum = (): Value => {
    let a = product();
    for (let sign = take("+", "-"); sign; sign = take("+", "-")) {
      const b = product();
      const by = b.isPercent && !a.isPercent ? a.number * b.number : b.number;
      a = { number: settle(sign === "+" ? a.number + by : a.number - by, a.number, by), isPercent: a.isPercent && b.isPercent };
      isWorked = true;
    }
    return a;
  };
  const product = (): Value => {
    let a = signed();
    for (let sign = take("*", "/", "of"); sign; sign = take("*", "/", "of")) {
      // "of" is said of a percent only.
      if (sign === "of" && !a.isPercent) {
        return fail();
      }
      const b = signed();
      a = { number: sign === "/" ? a.number / b.number : a.number * b.number, isPercent: false };
      isWorked = true;
    }
    return a;
  };
  // A minus binds less than a power: -2^2 is -4.
  const signed = (): Value => {
    if (take("-")) {
      const a = signed();
      return { number: -a.number, isPercent: a.isPercent };
    }
    const a = percent();
    if (!take("^")) {
      return a;
    }
    const b = signed();
    isWorked = true;
    return Math.abs(b.number) > BIGGEST_POWER ? fail() : { number: a.number ** b.number, isPercent: false };
  };
  const percent = (): Value => {
    const a = atom();
    if (!take("%")) {
      return a;
    }
    isWorked = true;
    return { number: a.number / 100, isPercent: true };
  };
  const atom = (): Value => {
    const token = tokens[at];
    if (token?.kind === "number") {
      at += 1;
      return { number: token.value, isPercent: false };
    }
    if (!take("(") || ++depth > DEEPEST) {
      return fail();
    }
    const a = sum();
    depth -= 1;
    // The last brackets may still be open while they are typed.
    return take(")") || at === tokens.length ? a : fail();
  };

  const { number } = sum();
  // A division by nothing and a number too large for us are no answer.
  return isBroken || at !== tokens.length || !Number.isFinite(number) ? undefined : { value: number, isWorked };
}

/** "km", "fluid ounces", "square feet". */
function unitOf(words: readonly string[]): Unit | undefined {
  return words.some(word => BITS.test(word)) ? undefined : BY_NAME.get(words.join(" ").toLowerCase());
}

//
// The answer.
//

/** The answer to `typed`, or undefined when it is neither a sum nor a conversion. `language` is a BCP 47 tag. */
export function answerTo(typed: string, language: string): Answer | undefined {
  const asked = typed.trim();
  if (asked.length > LONGEST || !/\d/.test(asked) || NOT_A_SUM.test(asked)) {
    return undefined;
  }
  const tokens = read(asked.replace(/[×]/g, "*").replace(/÷/g, "/").replace(/−/g, "-"), language);
  if (!tokens) {
    return undefined;
  }
  const own = language.split("-")[0]!;
  const ofWords = new Set([OF.en!, OF[own] ?? OF.en!]);
  const inWords = new Set(`${IN.en} ${IN[own] ?? ""}`.split(" "));
  // A conversion is a value, a unit, "in" and a unit. Its units are the words from the first one that
  // is not an "of" of a percent.
  const first = tokens.findIndex((token, i) => {
    const before = tokens[i - 1];
    return token.kind === "word" && !(ofWords.has(token.word.toLowerCase()) && before?.kind === "sign" && before.sign === "%");
  });
  const result = work(first < 0 ? tokens : tokens.slice(0, first), ofWords);
  if (!result) {
    return undefined;
  }
  if (first < 0) {
    if (!result.isWorked) {
      return undefined;
    }
    return { kind: "sum", asked, shown: write(result.value, 12, language, true), copied: write(result.value, 12, language, false) };
  }
  const rest = tokens.slice(first);
  const words = rest.flatMap(token => (token.kind === "word" ? [token.word] : []));
  if (words.length !== rest.length) {
    return undefined;
  }
  // "in" is also inches: each "in" is tried as the one between the two units.
  for (let i = 1; i < words.length - 1; i++) {
    const from = inWords.has(words[i]!.toLowerCase()) ? unitOf(words.slice(0, i)) : undefined;
    const to = from && unitOf(words.slice(i + 1));
    if (from && to && from.dimension === to.dimension) {
      const base = result.value * from.factor + from.offset;
      const value = settle(base - to.offset, base, to.offset) / to.factor;
      if (!Number.isFinite(value)) {
        return undefined;
      }
      const shown = `${write(value, 6, language, true)} ${to.symbol}`;
      return { kind: "conversion", asked, shown, copied: `${write(value, 6, language, false)} ${to.symbol}` };
    }
  }
  return undefined;
}
