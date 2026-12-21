// The animated number's pure parts (animatedNumber.tsx): a value formatted into the cells it is
// drawn in, and which way a change rolls. Kept apart from the component so the unit tests can
// run them without a renderer (test/number-cells.test.mjs).

/**
 * How the number is written. Separators (the group separator, the decimal point, the clock's
 * colon, a minus sign) never roll; only digits do.
 *
 * - `number`: the locale's digits and separators (`1,204`, `-3.50`), with `fractionDigits`
 *   decimals, always that many (default 0), grouped unless `hasGrouping` is false; `prefix` and
 *   `suffix` are written as given (a unit: `12 km`).
 * - `currency`: the locale's way of writing an amount in `currency` (an ISO 4217 code: `USD`,
 *   `EUR`), its sign where the locale puts it, with `fractionDigits` decimals (default: the
 *   currency's own, 2 for most).
 * - `clock`: a count of whole seconds as a clock, for a countdown: `m:ss` (`1:05`), `mm:ss`
 *   (`01:05`), `h:mm:ss` (`1:05:09`), `hh:mm:ss` (`01:05:09`), or `auto`: `h:mm:ss` from an
 *   hour up, `m:ss` below. A fraction of a second is dropped; the caller rounds (a countdown
 *   usually rounds up).
 */
export type AnimatedNumberFormat =
  | { readonly kind: "number"; readonly fractionDigits?: number; readonly hasGrouping?: boolean; readonly prefix?: string; readonly suffix?: string }
  | { readonly kind: "currency"; readonly currency: string; readonly fractionDigits?: number }
  | { readonly kind: "clock"; readonly pattern: "m:ss" | "mm:ss" | "h:mm:ss" | "hh:mm:ss" | "auto" };

/** Which way changed digits roll: by comparing the new value with the old (`byValue`: up when
 *  it grows), or always `up` or `down` (a countdown rolls down). */
export type RollDirection = "byValue" | "up" | "down";

/**
 * One cell of the drawn number. `key` names its place: `prefix` and `suffix` for the text before
 * the first digit and after the last (always there, empty when there is none, so that a sign
 * that comes or goes changes a cell's text and never adds or removes one), otherwise its place
 * counted from the end of what lies between (`0` is the last character), so a number that gains
 * a digit at its front adds a cell there and keeps every other cell's key.
 */
export interface NumberCell {
  readonly key: string;
  readonly text: string;
  readonly isDigit: boolean;
}

// A decimal digit of any script: ASCII, Arabic-Indic, Devanagari and the rest.
const DIGIT = /\p{Nd}/u;

/** The value as text, in the format and locale given (the runtime's locale when undefined). */
export function formatNumber(value: number, format: AnimatedNumberFormat, locale: string | undefined): string {
  if (format.kind === "clock") {
    return formatClock(value, format.pattern);
  }
  if (format.kind === "currency") {
    const digits = format.fractionDigits;
    return new Intl.NumberFormat(locale, { style: "currency", currency: format.currency, minimumFractionDigits: digits, maximumFractionDigits: digits }).format(value);
  }
  const digits = format.fractionDigits ?? 0;
  const text = new Intl.NumberFormat(locale, { minimumFractionDigits: digits, maximumFractionDigits: digits, useGrouping: format.hasGrouping ?? true }).format(value);
  return `${format.prefix ?? ""}${text}${format.suffix ?? ""}`;
}

function formatClock(value: number, pattern: "m:ss" | "mm:ss" | "h:mm:ss" | "hh:mm:ss" | "auto"): string {
  if (!Number.isFinite(value)) {
    return String(value);
  }
  const total = Math.trunc(Math.abs(value));
  const sign = value < 0 && total > 0 ? "-" : "";
  const [h, m, s] = [Math.floor(total / 3600), Math.floor((total % 3600) / 60), total % 60];
  const two = (n: number) => String(n).padStart(2, "0");
  const withHours = pattern === "h:mm:ss" || pattern === "hh:mm:ss" || (pattern === "auto" && h > 0);
  if (withHours) {
    return `${sign}${pattern === "hh:mm:ss" ? two(h) : h}:${two(m)}:${two(s)}`;
  }
  // Without an hours field the minutes hold the whole count (90 minutes: 90:00).
  const minutes = h * 60 + m;
  return `${sign}${pattern === "mm:ss" ? two(minutes) : minutes}:${two(s)}`;
}

/** The text split into cells: what comes before the first digit and after the last are one
 *  cell each, and every character between is a cell of its own, keyed from the end. */
export function numberCells(text: string): NumberCell[] {
  const chars = Array.from(text);
  const first = chars.findIndex((c) => DIGIT.test(c));
  const last = chars.findLastIndex((c) => DIGIT.test(c));
  const middle = first < 0 ? [] : chars.slice(first, last + 1);

  return [
    { key: "prefix", text: first < 0 ? text : chars.slice(0, first).join(""), isDigit: false },
    ...middle.map((c, i) => ({ key: String(middle.length - 1 - i), text: c, isDigit: DIGIT.test(c) })),
    { key: "suffix", text: first < 0 ? "" : chars.slice(last + 1).join(""), isDigit: false },
  ];
}

/** Which way a change from `previous` to `next` rolls. */
export function rollOf(previous: number, next: number, direction: RollDirection): "up" | "down" {
  if (direction !== "byValue") {
    return direction;
  }
  return next < previous ? "down" : "up";
}
