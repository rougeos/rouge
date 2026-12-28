// Translation files (localization's stage 4; docs/making-an-app.md, "Languages").
//
// A package's translations are `locales/<language>.json` beside its package.json, one entry a
// message of its code, under the message's id:
//
//   { "language": "de", "messages": { "TQ-bAXky": {
//       "source": { "match": ["count"], "one": "{$count} item", "other": "{$count} items" },
//       "where": ["src/files.tsx:90"], "state": "draft",
//       "translation": { "match": ["count"], "one": "{$count} Objekt", "other": "{$count} Objekte" } } } }
//
// A slot is one line of text with `{$value}` and `{#tag}…{/tag}`; a translation that needs another
// shape is a whole MessageFormat 2 message, a string that starts with ".input". There is no English
// file: the code is the English. The build turns the files into what an app reads: for each
// language, each id's translation in MessageFormat 2. The reasons of kit.permissions are messages
// too, though they stand in package.json (declaration.mjs).
import { existsSync, mkdirSync, readdirSync, readFileSync, realpathSync, rmSync, statSync, writeFileSync } from "node:fs";
import { dirname, join, relative, resolve, sep } from "node:path";
import { transformIntl } from "../../intl/src/transform.mjs";
import { parseMessage, plainText, writeMessage, writePattern } from "../../intl/src/messageFormat.ts";
import { usesOf, usesOfPattern } from "../../intl/src/uses.ts";
import { MAX_REASON, readDeclaration, reasonId, reasonProblem } from "./declaration.mjs";

//
// Constants.
//

const STATES = ["new", "draft", "translated", "stale"];
/** A change of English is followed when the two texts are at least this alike. */
const ALIKE = 0.6;
const byName = (a, b) => (a < b ? -1 : a > b ? 1 : 0);

//
// Languages.
//

/** Why `language` is not the name of a catalog, or undefined: a BCP 47 tag as it is written. */
export function languageProblem(language) {
  let canonical;
  try {
    [canonical] = Intl.getCanonicalLocales(language);
  } catch {}
  if (canonical !== language) return `${JSON.stringify(language)} is not a language as BCP 47 writes it (de, pt-BR, zh-Hant)`;
  if (new Intl.Locale(language).language === "en") return "English is the code's own: it has no file";
  return undefined;
}

const nameOf = (language) => new Intl.DisplayNames("en", { type: "language" }).of(language);

//
// The code.
//

function sourcesOf(dir, out = []) {
  if (!existsSync(dir)) return out;
  for (const name of readdirSync(dir).sort(byName)) {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) {
      if (name !== "node_modules" && name !== "test") sourcesOf(path, out);
    } else if (/\.[jt]sx?$/.test(name) && !/\.(canvas|test|d)\.[jt]sx?$/.test(name)) {
      out.push(path);
    }
  }
  return out;
}

/** Every message of the package: those of its `src` by id, in the order of the files and their
 *  lines, then the reasons of its permissions. */
export function codeMessages(dir) {
  const messages = new Map();
  for (const file of sourcesOf(join(dir, "src"))) {
    const at = relative(dir, file).split(sep).join("/");
    const { messages: found, diagnostics } = transformIntl(readFileSync(file, "utf8"), at);
    const errors = diagnostics.filter((d) => d.level === "error");
    if (errors.length) throw new Error(errors.map((d) => `${join(dir, d.file)}:${d.line}:${d.column}  ${d.message}`).join("\n"));
    for (const m of found.sort((a, b) => a.line - b.line || a.column - b.column)) {
      const known = messages.get(m.id);
      if (!known) {
        messages.set(m.id, { id: m.id, message: m.message, context: m.context, note: m.note, file: at, where: [`${at}:${m.line}`] });
      } else if (known.message !== m.message) {
        throw new Error(`${join(dir, at)}:${m.line}  the id ${m.id} is given to two texts: ${JSON.stringify(known.message)} and ${JSON.stringify(m.message)}`);
      } else {
        known.where.push(`${at}:${m.line}`);
      }
    }
  }
  for (const [word, { reason }] of Object.entries(readDeclaration(dir).permissions ?? {})) {
    const id = reasonId(word);
    const at = `package.json: kit.permissions.${word}.reason`;
    const message = writeMessage({ kind: "pattern", inputs: [], pattern: [{ kind: "text", value: reason }] });
    const note = `Why the app asks for this (${word}), shown where the person is asked. One line, at most ${MAX_REASON} characters.`;
    messages.set(id, { id, message, note, file: at, where: [at], isReason: true });
  }
  return messages;
}

//
// Slots.
//

const keyOf = (keys) => keys.map((k) => (k.kind === "*" ? "other" : k.value)).join(" ");

/** The English as the file holds it: a line, or the slots of its choice. */
export function sourceSlots(message) {
  const m = parseMessage(message);
  if (m.kind === "pattern") return writePattern(m.pattern);
  return { match: [...m.selectors], ...Object.fromEntries(m.variants.map((v) => [keyOf(v.keys), writePattern(v.pattern)])) };
}

/** The keys a translation of `english` (parsed, with a choice) has in `language`: for a number,
 *  the exact values the English has and the language's plural categories; for a case, the
 *  English's own. */
function slotKeys(english, language) {
  const each = english.selectors.map((name, i) => {
    const input = english.inputs.find((x) => x.name === name);
    const theirs = [...new Set(english.variants.map((v) => v.keys[i]).filter((k) => k.kind !== "*").map((k) => k.value))];
    if (input.fn === "string") return [...theirs, "other"];
    const exact = theirs.filter((k) => /^-?[0-9]/.test(k));
    if (input.options.select === "exact") return [...exact, "other"];
    const type = input.options.select === "ordinal" ? "ordinal" : "cardinal";
    const categories = new Intl.PluralRules(language, { type }).resolvedOptions().pluralCategories;
    const order = ["zero", "one", "two", "few", "many"].filter((c) => categories.includes(c));
    return [...exact, ...order, "other"];
  });
  return each.reduce((all, keys) => all.flatMap((a) => keys.map((k) => [...a, k])), [[]]);
}

/** An empty translation of `message` for `language`. */
export function emptyTranslation(message, language) {
  const m = parseMessage(message);
  if (m.kind === "pattern") return "";
  return { match: [...m.selectors], ...Object.fromEntries(slotKeys(m, language).map((keys) => [keys.join(" "), ""])) };
}

const isEmpty = (translation) =>
  translation === undefined || translation === "" || (typeof translation === "object" && translation !== null && Object.entries(translation).every(([k, v]) => k === "match" || v === ""));

/** The English variant a translation's keys answer to: each key the English does not have is its
 *  `other`. */
function englishFor(english, keys) {
  const known = keys.map((key, i) => (english.variants.some((v) => v.keys[i].kind !== "*" && v.keys[i].value === key) ? key : "other"));
  return english.variants.find((v) => v.keys.every((k, i) => (k.kind === "*" ? known[i] === "other" : k.value === known[i]))) ?? english.variants.at(-1);
}

const listed = (names) => [...names].sort(byName).join(", ");
const tagsOf = (uses) => listed([...uses.tags].map(([tag, n]) => (n > 1 ? `${tag} ×${n}` : tag)));

/** What one line of a translation lacks or adds, beside the English line it answers to and the
 *  whole English. */
function slotProblem(theirs, ours, all, where) {
  for (const name of ours.values) {
    if (!theirs.values.has(name)) return { kind: "value", text: `{$${name}} is in the English and not in the translation${where}` };
  }
  for (const name of theirs.values) {
    if (!all.values.has(name)) return { kind: "value", text: `{$${name}} is in the translation and not in the English${where}` };
  }
  if (tagsOf(theirs) !== tagsOf(ours)) return { kind: "tag", text: `the English has the tags ${tagsOf(ours) || "none"}, the translation ${tagsOf(theirs) || "none"}${where}` };
  return undefined;
}

/**
 * A translation read: `{ text }`, the MessageFormat 2 the app reads; `{ problem: { kind, text } }`,
 * kind "syntax", "value", "tag" or "plural"; or `{}`, when there is none yet.
 */
export function readTranslation(message, translation, language) {
  if (isEmpty(translation)) return {};
  const english = parseMessage(message);
  const all = usesOf(english);
  const wrong = (kind, text) => ({ problem: { kind, text } });
  const parsed = (text, where) => {
    try {
      return { m: parseMessage(text) };
    } catch (e) {
      return wrong("syntax", `${e.message}${where}`);
    }
  };
  if (typeof translation === "string" && translation.startsWith(".input")) {
    const { m, problem } = parsed(translation, "");
    if (problem) return { problem };
    const bad = slotProblem(usesOf(m), all, all, "");
    return bad ? { problem: bad } : { text: writeMessage(m) };
  }
  const slot = (text, where) => parsed(`{{${text}}}`, where);
  if (english.kind === "pattern") {
    if (typeof translation !== "string") return wrong("syntax", "the translation is a line of text: the English has no choice");
    const { m, problem } = slot(translation, "");
    if (problem) return { problem };
    const bad = slotProblem(usesOfPattern(m.pattern), usesOfPattern(english.pattern), all, "");
    return bad ? { problem: bad } : { text: writeMessage({ kind: "pattern", inputs: [], pattern: m.pattern }) };
  }
  if (typeof translation !== "object" || translation === null || Array.isArray(translation)) {
    return wrong("plural", `the English chooses on ${english.selectors.join(" and ")}: the translation is its slots, or a whole message that starts with .input`);
  }
  if (JSON.stringify(translation.match) !== JSON.stringify(english.selectors)) return wrong("syntax", `"match" is ${JSON.stringify(english.selectors)}, as the English's`);
  const wanted = slotKeys(english, language);
  const names = wanted.map((keys) => keys.join(" "));
  const extra = Object.keys(translation).find((k) => k !== "match" && !names.includes(k));
  const empty = names.find((k) => !Object.hasOwn(translation, k) || translation[k] === "");
  const needs = `${nameOf(language)} needs ${names.map((n) => `"${n}"`).join(", ")}`;
  if (extra !== undefined) return wrong("plural", `${needs}; "${extra}" is not one of them`);
  if (empty !== undefined) return wrong("plural", `${needs}; "${empty}" is empty`);
  const variants = [];
  for (const keys of wanted) {
    const key = keys.join(" ");
    const where = ` (in "${key}")`;
    if (typeof translation[key] !== "string") return wrong("syntax", `a slot is a line of text${where}`);
    const { m, problem } = slot(translation[key], where);
    if (problem) return { problem };
    const bad = slotProblem(usesOfPattern(m.pattern), usesOfPattern(englishFor(english, keys).pattern), all, where);
    if (bad) return { problem: bad };
    variants.push({ keys: keys.map((k) => (k === "other" ? { kind: "*" } : { kind: "literal", value: k })), pattern: m.pattern });
  }
  return { text: writeMessage({ kind: "select", inputs: english.inputs, selectors: english.selectors, variants }) };
}

//
// The files.
//

const fileOf = (dir, language) => join(dir, "locales", `${language}.json`);

/** The languages the package has files for. A file whose name is no language is an error. */
export function languagesOf(dir) {
  const folder = join(dir, "locales");
  if (!existsSync(folder)) return [];
  return readdirSync(folder).sort(byName).map((name) => {
    const language = name.replace(/\.json$/, "");
    const problem = name === language ? "it is not <language>.json" : languageProblem(language);
    if (problem) throw new Error(`${join(folder, name)}: ${problem}`);
    return language;
  });
}

/** The entries of one language's file, by id: none when there is no file. */
export function readEntries(dir, language) {
  const path = fileOf(dir, language);
  if (!existsSync(path)) return new Map();
  let file;
  try {
    file = JSON.parse(readFileSync(path, "utf8"));
  } catch (e) {
    throw new Error(`${path}: it is not JSON: ${e.message}`);
  }
  const isObject = (v) => typeof v === "object" && v !== null && !Array.isArray(v);
  if (!isObject(file) || !isObject(file.messages)) throw new Error(`${path}: it has no "messages"`);
  const entries = new Map(Object.entries(file.messages));
  for (const [id, e] of entries) {
    if (!isObject(e) || !STATES.includes(e.state)) throw new Error(`${path}: the entry ${id} has no "state" of ${STATES.join(", ")}`);
  }
  return entries;
}

function writeEntries(dir, language, entries) {
  mkdirSync(join(dir, "locales"), { recursive: true });
  writeFileSync(fileOf(dir, language), `${JSON.stringify({ language, messages: Object.fromEntries(entries) }, null, 2)}\n`);
}

/** How alike two texts are, from 0 to 1: the pairs of letters they share (Dice's measure). */
function likeness(a, b) {
  const text = (source) => (typeof source === "string" ? source : Object.entries(source).filter(([k]) => k !== "match").map(([, v]) => v).join(" ")).toLowerCase();
  const pairs = (s) => Array.from({ length: Math.max(s.length - 1, 0) }, (_, i) => s.slice(i, i + 2));
  const [x, y] = [text(a), text(b)];
  if (x === y) return 1;
  const left = pairs(y);
  let shared = 0;
  for (const p of pairs(x)) {
    const i = left.indexOf(p);
    if (i < 0) continue;
    left.splice(i, 1);
    shared++;
  }
  const all = pairs(x).length + pairs(y).length;
  return all ? (2 * shared) / all : 0;
}

/**
 * One language's entries as the code has them now. A text that is new where a like one of the same
 * file has gone takes its translation, marked stale with the old English: never as current.
 * A text moved to another file keeps its id, and so its entry; one that is moved and changed at
 * once starts anew.
 */
export function updatedEntries(messages, before, language) {
  const gone = [...before].filter(([id]) => !messages.has(id));
  const fileIn = (entry) => String(entry.where?.[0] ?? "").replace(/:[0-9]+$/, "");
  const pairs = [...messages.values()]
    .filter((m) => !before.has(m.id))
    .flatMap((m) => gone.filter(([, e]) => fileIn(e) === m.file && !isEmpty(e.translation)).map(([id, e]) => ({ m, id, e, score: likeness(e.source, sourceSlots(m.message)) })))
    .filter((p) => p.score >= ALIKE)
    .sort((a, b) => b.score - a.score || byName(a.m.where[0], b.m.where[0]));
  const carried = new Map();
  const taken = new Set();
  for (const p of pairs) {
    if (carried.has(p.m.id) || taken.has(p.id)) continue;
    carried.set(p.m.id, p.e);
    taken.add(p.id);
  }
  const counts = { new: 0, changed: 0, removed: gone.length - taken.size, kept: 0 };
  const entries = new Map();
  for (const m of messages.values()) {
    const source = sourceSlots(m.message);
    const old = before.get(m.id) ?? carried.get(m.id);
    let state = "new";
    let previous;
    let translation = emptyTranslation(m.message, language);
    if (old && !isEmpty(old.translation)) {
      translation = old.translation;
      const isSame = before.has(m.id) && JSON.stringify(old.source) === JSON.stringify(source);
      state = isSame ? old.state : "stale";
      previous = isSame ? old.previous : (old.previous ?? old.source);
      counts[isSame ? "kept" : "changed"]++;
    } else {
      counts[before.has(m.id) ? "kept" : "new"]++;
    }
    entries.set(m.id, {
      source,
      ...(m.context ? { context: m.context } : {}),
      ...(m.note ? { note: m.note } : {}),
      where: m.where,
      state,
      ...(state === "stale" && previous !== undefined ? { previous } : {}),
      // Why a draft is a guess, for the person who reads it: gone when the English changes.
      ...(state !== "stale" && old?.unsure ? { unsure: old.unsure } : {}),
      translation,
    });
  }
  return { entries, counts };
}

/** Writes every file of the package (and of `languages`) as the code is now; a line a file. */
export function extract(dir, languages = []) {
  const messages = codeMessages(dir);
  return [...new Set([...languagesOf(dir), ...languages])].sort(byName).map((language) => {
    const { entries, counts } = updatedEntries(messages, readEntries(dir, language), language);
    writeEntries(dir, language, entries);
    return `${language}.json: ${counts.new} new, ${counts.changed} changed (kept, stale), ${counts.removed} removed, ${counts.kept} kept`;
  });
}

//
// The check.
//

/**
 * The messages of one language of a package against its file: `{ texts, problems, drafts, count }`,
 * `texts` each usable translation by id, `problems` each `{ language, kind, id, where, text }` with
 * kind "syntax", "value", "tag", "plural" (broken: the file is wrong), "missing" or "stale".
 */
export function checkLanguage(messages, dir, language) {
  const texts = new Map();
  const problems = [];
  let drafts = 0;
  let entries = new Map();
  try {
    entries = readEntries(dir, language);
  } catch (e) {
    problems.push({ language, kind: "syntax", id: "-", where: `locales/${language}.json`, text: e.message });
    return { texts, problems, drafts, count: messages.size };
  }
  for (const m of messages.values()) {
    const entry = entries.get(m.id);
    const report = (kind, text) => problems.push({ language, kind, id: m.id, where: m.where[0], text });
    const read = entry ? readTranslation(m.message, entry.translation, language) : {};
    const isStale = !!entry && (entry.state === "stale" || JSON.stringify(entry.source) !== JSON.stringify(sourceSlots(m.message)));
    // A translation of an older English may well not fit the new one: that is stale, not broken.
    if (read.problem && (read.problem.kind === "syntax" || !isStale)) {
      report(read.problem.kind, read.problem.text);
      continue;
    }
    // A reason goes into the package as plain text, which the system holds to its own rules.
    const plain = m.isReason && read.text !== undefined ? plainText(read.text) : undefined;
    const unfit = m.isReason && read.text !== undefined ? (plain === undefined ? "a reason is text alone, with nothing in {}" : reasonProblem(plain)) : undefined;
    if (unfit) {
      report("reason", unfit);
      continue;
    }
    if (read.text !== undefined) texts.set(m.id, read.text);
    if (!entry || isEmpty(entry.translation)) report("missing", JSON.stringify(sourceSlots(m.message)));
    else if (isStale) report("stale", `the English changed${entry.previous === undefined ? "" : ` from ${JSON.stringify(entry.previous)}`} to ${JSON.stringify(sourceSlots(m.message))}`);
    else if (entry.state === "draft") drafts++;
  }
  return { texts, problems, drafts, count: messages.size };
}

export const isBroken = (problem) => problem.kind !== "missing" && problem.kind !== "stale";

export const problemLine = (p) => `${p.language}  ${p.kind}  ${p.id}  ${p.where}  ${p.text}`;

/** `kit.languages` of the package in `dir`, English left out: what it ships in. */
export function declaredLanguages(dir) {
  const file = join(dir, "package.json");
  const languages = existsSync(file) ? (JSON.parse(readFileSync(file, "utf8")).kit?.languages ?? []) : [];
  return languages.filter((l) => new Intl.Locale(l).language !== "en");
}

//
// The build.
//

/** The packages of ours that hold these source files: the nearest folder above each with a
 *  package.json, what npm installed from outside left out. */
export function packagesOf(files) {
  const found = new Set();
  for (const file of files) {
    if (!existsSync(file)) continue;
    let dir = dirname(realpathSync(file));
    if (dir.includes(`${sep}node_modules${sep}`)) continue;
    while (!existsSync(join(dir, "package.json")) && dir !== dirname(dir)) dir = dirname(dir);
    found.add(dir);
  }
  return [...found].sort(byName);
}

/**
 * What the app in `app` reads in each language: `{ <language>: { language, isDeclared, messages } }`,
 * from the files of `packages` (the app's own last, so that it wins). Throws on a broken file, and
 * on a missing or stale text in a language the app declares.
 */
export function compileCatalogs({ app, packages }) {
  const home = app && existsSync(app) ? realpathSync(app) : undefined;
  const all = [...packages.filter((p) => p !== home), ...(home && packages.includes(home) ? [home] : [])];
  const declared = home ? declaredLanguages(home) : [];
  const languages = [...new Set([...declared, ...all.flatMap(languagesOf)])].sort(byName);
  const code = languages.length ? all.map((dir) => ({ dir, messages: codeMessages(dir) })).filter((p) => p.messages.size || languagesOf(p.dir).length) : [];
  const catalogs = {};
  const failed = [];
  for (const language of languages) {
    const messages = {};
    const isDeclared = declared.includes(language);
    for (const { dir, messages: own } of code) {
      const { texts, problems } = checkLanguage(own, dir, language);
      failed.push(...problems.filter((p) => isBroken(p) || isDeclared).map((p) => problemLine({ ...p, where: join(dir, p.where) })));
      for (const [id, text] of texts) messages[id] = text;
    }
    catalogs[language] = { language, isDeclared, messages };
  }
  if (failed.length) throw new Error(`translations that cannot ship (kit-react intl check):\n  ${failed.join("\n  ")}`);
  return catalogs;
}

/** Where a bundle's catalogs are, as the app looks for them (packages/intl/src/language.ts). */
export const catalogFolderOf = (bundle) => resolve(bundle).replace(/\.[cm]?js$/, ".locales");

/** The catalogs as files: `{ <path>: text }`. */
export const catalogFiles = (folder, catalogs) => Object.fromEntries(Object.entries(catalogs).map(([language, c]) => [join(folder, `${language}.json`), `${JSON.stringify(c)}\n`]));

/** Writes a bundle's catalogs, and takes away those of an earlier build. */
export function writeCatalogs(bundle, catalogs) {
  const folder = catalogFolderOf(bundle);
  rmSync(folder, { recursive: true, force: true });
  const files = catalogFiles(folder, catalogs);
  if (Object.keys(files).length) mkdirSync(folder, { recursive: true });
  for (const [path, text] of Object.entries(files)) writeFileSync(path, text);
}
