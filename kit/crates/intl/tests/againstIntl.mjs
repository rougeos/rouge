// What the platform's `Intl` says of the values that `against-intl.sh` compares.
//
//   node againstIntl.mjs FILE
import { writeFileSync } from "node:fs";
const now = Date.parse("2026-12-18T14:05:00Z"), zone = "+01:00";
const languages = ["en", "en-GB", "fr", "de-CH", "es", "da", "ru", "ja", "zh-TW", "ar-EG", "he", "fa", "th", "hi"];
const cases = [];
const iso = (ms) => new Date(ms).toISOString().replace(".000Z", "Z");
const add = (language, value, fn, text) => cases.push({ language, value, function: fn, text });
const FIELDS = { "year-month-day": ["year", "month", "day"], "year-month-day-weekday": ["year", "month", "day", "weekday"], "month-day": ["month", "day"], "month-day-weekday": ["month", "day", "weekday"], "year-month": ["year", "month"], weekday: ["weekday"] };
const dtf = (l, o) => new Intl.DateTimeFormat(l, { timeZone: zone, ...o });
for (const l of languages) {
  const t = { time: iso(now) };
  for (const length of ["long", "medium", "short"]) add(l, t, length === "medium" ? ":date" : `:date length=${length}`, dtf(l, { dateStyle: length }).format(now));
  for (const fields of ["month-day", "year-month-day-weekday", "year-month", "weekday"]) {
    const o = {}; for (const f of FIELDS[fields]) o[f] = f === "month" || f === "weekday" ? "long" : "numeric";
    add(l, t, `:date fields=${fields} length=long`, dtf(l, o).format(now));
  }
  add(l, t, ":time", dtf(l, { timeStyle: "short" }).format(now));
  add(l, t, ":datetime", dtf(l, { dateStyle: "medium", timeStyle: "short" }).format(now));
  const r = (style, numeric) => new Intl.RelativeTimeFormat(l, { style, numeric });
  const ago = (seconds) => ({ time: iso(now + seconds * 1000) });
  add(l, ago(-20), ":kit:relative", r("long", "auto").format(0, "second"));
  add(l, ago(-150), ":kit:relative", r("long", "always").format(-2, "minute"));
  add(l, ago(3 * 3600 + 5), ":kit:relative style=short", r("short", "always").format(3, "hour"));
  add(l, ago(-86400), ":kit:relative", r("long", "auto").format(-1, "day"));
  add(l, ago(-15 * 86400), ":kit:relative", r("long", "always").format(-2, "week"));
  add(l, ago(-35 * 86400), ":kit:relative", r("long", "always").format(-1, "month"));
  add(l, ago(-800 * 86400), ":kit:relative", r("long", "always").format(-2, "year"));
  for (const [type, t] of [["and", "conjunction"], ["or", "disjunction"]]) add(l, ["Ada", "Grace", "Linus"], `:kit:list type=${type}`, new Intl.ListFormat(l, { type: t }).format(["Ada", "Grace", "Linus"]));
  const d = (style, o) => new Intl.DurationFormat(l, { style, ...o });
  add(l, 3900, ":kit:duration", d("short").format({ hours: 1, minutes: 5 }));
  add(l, 183725, ":kit:duration style=long", d("long").format({ days: 2, hours: 3 }));
  add(l, 3723, ":kit:duration style=clock", d("digital").format({ hours: 1, minutes: 2, seconds: 3 }));
  add(l, 0.425, ":percent", new Intl.NumberFormat(l, { style: "percent" }).format(0.425));
  add(l, -1234.5, ":currency currency=EUR", new Intl.NumberFormat(l, { style: "currency", currency: "EUR" }).format(-1234.5));
}
add("ja", 1234.5, ":currency currency=JPY", new Intl.NumberFormat("ja", { style: "currency", currency: "JPY" }).format(1234.5));
add("es", ["Ada", "Iris"], ":kit:list", new Intl.ListFormat("es").format(["Ada", "Iris"]));
for (const l of ["en-US-u-hc-h23", "fr-u-ca-buddhist", "ar-EG-u-nu-latn"]) add(l, { time: iso(now) }, ":datetime", dtf(l, { dateStyle: "medium", timeStyle: "short" }).format(now));
writeFileSync(process.argv[2], JSON.stringify(cases));
console.log(`Intl's data is CLDR ${process.versions.cldr}`);
