// Coverage of Tailwind's utilities by the Rune mapper: every class Tailwind lists (its design
// system's class list, as the editor extension completes them) is resolved alone and counted as
// full (no issue), partly (an "info: partly" note) or not (a warning or error), by family.
//   node packages/tailwind-rune/src/coverage.mjs app/src/app.css > results/tailwind-coverage.json
import { createResolver, FAMILY_OF_PROP } from "./resolve.mjs";

const css = process.argv[2];
const r = await createResolver({ cssFile: css });
const list = r.designSystem.getClassList().map(([c]) => c);
const fam = {};
const byProp = {};
for (const c of list) {
  const d = r.utilityDecls(c);
  const props = (d.decls ?? []).map(([p]) => p).filter((p) => !p.startsWith("--tw-"));
  const first = props[0] ?? (d.decls ?? []).map(([p]) => p)[0] ?? (d.unsupported ? "selector" : "unknown");
  let family = "other";
  for (const [re, f] of FAMILY_OF_PROP) if (re.test(first)) { family = f; break; }
  if (d.unsupported && /children|siblings/.test(d.unsupported)) family = /^(space|divide)/.test(c) ? (c.startsWith("space") ? "spacing" : "borders and radius") : family;
  if (first.startsWith("--rune")) family = "ours (rune.css)";
  // Insets only mean something on an absolutely placed element.
  const { issues } = r.resolveClasses(/^(top|left|right|bottom|inset)/.test(first) ? ["absolute", c] : [c]);
  let level = issues.some((i) => i.level === "error" || i.level === "warning") ? "not" : issues.some((i) => i.level === "info") ? "partly" : "full";
  // A class that only sets a Tailwind variable counts as its consumer does.
  const VAR_CONSUMER = [
    [/^--tw-drop-shadow/, "filters", "not"], [/^--tw-(inset-shadow|text-shadow)/, "effects and shadows", "not"],
    [/^--tw-mask/, "effects and shadows", "not"], [/^--tw-inset-ring/, "borders and radius", "not"],
    [/^--tw-scroll-snap/, "interactivity", "not"], [/^--tw-(duration|ease)/, "transitions and animation", null],
  ];
  for (const [re, f, lv] of VAR_CONSUMER) if (re.test(first)) { family = f; if (lv) level = lv; }
  if (level === "not" && !issues.length) issues.push({ level: "warning", message: `its variable feeds a property Rune does not draw (${first})` });
  const f = (fam[family] ??= { full: 0, partly: 0, not: 0, notExamples: new Set(), partlyExamples: new Set() });
  f[level]++;
  const why = issues.find((i) => i.level !== "info" || level === "partly")?.message?.replace(/^not supported: /, "");
  if (level === "not" && f.notExamples.size < 12) f.notExamples.add(`${first}: ${why}`);
  if (level === "partly" && f.partlyExamples.size < 8) f.partlyExamples.add(`${first}: ${why}`);
  const bp = (byProp[first] ??= { family, full: 0, partly: 0, not: 0 });
  bp[level]++;
}
// By property: a CSS property (or Tailwind variable) is "full" if all its classes map fully,
// "not" if none map, else "partly". This removes the weight of the colour and spacing scales.
for (const v of Object.values(byProp)) {
  const f = (fam[v.family].props ??= { full: [], partly: [], not: [] });
  const k = Object.entries(byProp).find(([, x]) => x === v)[0];
  f[v.not === 0 && v.partly === 0 ? "full" : v.full === 0 && v.partly === 0 ? "not" : "partly"].push(k);
}
const out = { classes: list.length, families: {}, properties: byProp };
for (const [k, v] of Object.entries(fam)) out.families[k] = { ...v, notExamples: [...v.notExamples], partlyExamples: [...v.partlyExamples] };
console.log(JSON.stringify(out, null, 1));
const rows = Object.entries(out.families).sort((a, b) => b[1].full + b[1].partly + b[1].not - (a[1].full + a[1].partly + a[1].not));
console.error("| family | classes | full | partly | not | properties full / partly / not |");
for (const [k, v] of rows) console.error(`| ${k} | ${v.full + v.partly + v.not} | ${v.full} | ${v.partly} | ${v.not} | ${v.props.full.length} / ${v.props.partly.length} / ${v.props.not.length} |`);
