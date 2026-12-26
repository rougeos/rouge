// What changed between two lists of the interface (docs/interface-number.md): `added`, which moves
// the step, and `broken`, which an app already built may not survive and which moves the number.
//
// The question is always the older bundle's: does what it sends still mean the same, and is it
// still told what it was told.

/** Types that take everything another took: a wider number. */
const WIDER = { u8: ["u16", "u32", "u64", "number"], u16: ["u32", "u64", "number"], u32: ["u64", "number"], u64: ["number"], i8: ["i16", "i32", "i64", "number"], i16: ["i32", "i64", "number"], i32: ["i64", "number"], i64: ["number"] };
const NAME = /[a-z_]+(?:::[a-z_]+)*::[A-Z]\w*(?:\.\w+)?/g;

function core(was, is, out) {
  const { added, broken } = out;
  // From the props down, the two names of each type side by side: a type renamed in the code is no
  // change of what is on the wire.
  const seen = new Set();
  const queue = [];
  const types = (at, a, b) => {
    const need = (t) => t.endsWith(", needed");
    if (need(b) && !need(a)) broken.push(`${at} must now be there`);
    a = a.replace(/, needed$/, "");
    b = b.replace(/, needed$/, "");
    if (a.endsWith(" or null") && !b.endsWith(" or null")) broken.push(`${at} no longer takes null`);
    a = a.replace(/ or null$/, "");
    b = b.replace(/ or null$/, "");
    const [x, y] = [a.match(NAME) ?? [], b.match(NAME) ?? []];
    if (a.replace(NAME, "#") !== b.replace(NAME, "#")) {
      if (!WIDER[a]?.includes(b)) broken.push(`${at} took ${a}, and takes ${b}`);
      return;
    }
    x.forEach((n, i) => queue.push([n, y[i], a.includes(`as ${n}`)]));
  };
  queue.push([was.props, is.props, false]);
  while (queue.length) {
    const [a, b, isOpaque] = queue.pop();
    if (seen.has(`${a} ${b}`)) continue;
    seen.add(`${a} ${b}`);
    if (isOpaque) {
      const [old, now] = [was.examples[a], is.examples[b]].map((l) => (l ?? []).map((e) => JSON.stringify(e)));
      // Whether each is still read is asked of the code, by the name (crates/core/tests/interface).
      if (a !== b) for (const e of old) if (!now.includes(e)) broken.push(`${a} is now ${b}, which has no example ${e}`);
      for (const e of now) if (!old.includes(e)) added.push(`${b} takes ${e}`);
      continue;
    }
    if (was.fields[a]) {
      const [old, now] = [was.fields[a], is.fields[b]];
      if (!now) broken.push(`${a} is gone`);
      else {
        for (const [f, t] of Object.entries(old)) f in now ? types(`${a}.${f}`, t, now[f]) : broken.push(`${a}.${f} is gone`);
        for (const [f, t] of Object.entries(now)) if (!(f in old)) (t.endsWith(", needed") ? broken : added).push(`${b}.${f} is new${t.endsWith(", needed") ? " and must be there" : ""}`);
      }
    }
    if (was.words[a]) {
      const [old, now] = [was.words[a], is.words[b]];
      if (!now) broken.push(`${a} is gone`);
      else {
        for (const [w, holds] of Object.entries(old)) {
          if (!(w in now)) broken.push(`${a} no longer knows ${w}`);
          else if (holds || now[w]) types(`${a}.${w}`, holds, now[w]);
        }
        for (const w of Object.keys(now)) if (!(w in old)) added.push(`${b} knows ${w}`);
      }
    }
  }
  for (const [place, words] of Object.entries(was.texts)) for (const w of words) if (!is.texts[place]?.includes(w)) broken.push(`${place} no longer knows ${w}`);
  for (const [place, words] of Object.entries(is.texts)) for (const w of words) if (!was.texts[place]?.includes(w)) added.push(`${place} knows ${w}`);

  names("kind of element", was.kinds, is.kinds, out);
  names("operation", was.operations, is.operations, out);
  names("request", requests(was), requests(is), out);
  for (const [bit, n] of Object.entries(was.listen)) if (is.listen[bit] !== n) broken.push(`the listen bit ${bit} was ${n}, and is ${is.listen[bit] ?? "gone"}`);
  for (const bit of Object.keys(is.listen)) if (!(bit in was.listen)) added.push(`the listen bit ${bit}`);
  // Every key of these is known to be read, by the core's own test.
  for (const part of ["batches", "requests", "templates"]) names(`key of the ${part}`, keys(was[part]), keys(is[part]), out);
  events(was.events, is.events, out);
}

const requests = (list) => [...new Set(list.requests.map((r) => r.op))];

function keys(v, into = new Set()) {
  if (Array.isArray(v)) v.forEach((x) => keys(x, into));
  else if (v && typeof v === "object") for (const [k, x] of Object.entries(v)) keys(x, into.add(k));
  return into;
}

function names(what, was, is, { added, broken }) {
  const [a, b] = [new Set(was), new Set(is)];
  for (const n of a) if (!b.has(n)) broken.push(`the ${what} ${n} is gone`);
  for (const n of b) if (!a.has(n)) added.push(`the ${what} ${n}`);
}

/** The fields of an event whose texts are words an app branches on. */
const WORDS = new Set(["t", "phase", "kind", "reason", "hold", "limit", "to"]);
const typeOf = (v) => (v === null ? "null" : Array.isArray(v) ? `[${v.map(typeOf)}]` : typeof v);

function events(was, is, { added, broken }) {
  for (const t of Object.keys(is)) if (!was[t]) added.push(`the event ${t}`);
  for (const [t, old] of Object.entries(was)) {
    const now = is[t];
    if (!now) {
      broken.push(`the event ${t} is gone`);
      continue;
    }
    const all = (list) => new Set(list.flatMap(Object.keys));
    const always = (list) => [...all(list)].filter((k) => list.every((e) => k in e));
    const says = (list, k, of) => new Set(list.filter((e) => k in e).map((e) => of(e[k])));
    for (const k of all(old)) {
      if (!all(now).has(k)) broken.push(`the event ${t} no longer has ${k}`);
      else if (always(old).includes(k) && !always(now).includes(k)) broken.push(`the event ${t} may now come without ${k}`);
      for (const y of says(now, k, typeOf)) if (!says(old, k, typeOf).has(y)) broken.push(`the event ${t}'s ${k} may now be ${y}`);
      if (!WORDS.has(k)) continue;
      const [a, b] = [says(old, k, String), says(now, k, String)];
      for (const w of a) if (!b.has(w)) broken.push(`the event ${t}'s ${k} no longer says ${w}`);
      for (const w of b) if (!a.has(w)) added.push(`the event ${t}'s ${k} may say ${w}`);
    }
    for (const k of all(now)) if (!all(old).has(k)) added.push(`the event ${t} has ${k}`);
  }
}

function launcher(was, is, replaced, out) {
  const { broken } = out;
  names("field of the declaration", was.declaration, is.declaration, out);
  names("font role", was.fonts, is.fonts, out);
  names("thing the launcher leaves in the process,", was.given, is.given, out);
  names("variable", was.environment, is.environment, out);
  const gone = (v) => `the variable ${v} is gone`;
  for (const [i, line] of broken.entries()) for (const [v, by] of Object.entries(replaced)) if (line === gone(v)) broken[i] = `${line} (${by} says it now)`;
  names("start command", Object.keys(was.startLine), Object.keys(is.startLine), out);
  for (const [c, flags] of Object.entries(was.startLine)) if (is.startLine[c]) names(`flag of ${c}`, flags, is.startLine[c], out);
  if (was.node !== is.node) broken.push(`Node was ${was.node}, and is ${is.node}`);
  if (was.launchFolder !== is.launchFolder) broken.push(`the launch folder's form was ${was.launchFolder}, and is ${is.launchFolder}`);
  members("function", "functions", was.functions, is.functions, out);
  for (const [form, m] of Object.entries(was.forms)) is.forms[form] ? members(`form ${form}'s`, `forms.${form}`, m, is.forms[form], out) : broken.push(`the form ${form} is gone`);
}

/** A function whose text changed may still serve an older bundle (one more answer, one more
 *  argument at the end). No tool can tell: it is `unclear`, and somebody says which. */
function members(what, at, was, is, { added, broken, unclear }) {
  for (const [n, text] of Object.entries(was)) {
    if (!(n in is)) broken.push(`the ${what} ${n} is gone`);
    else if (is[n] !== text) unclear.push({ at: `${at}.${n}`, text: `${text}  ->  ${is[n]}` });
  }
  for (const n of Object.keys(is)) if (!(n in was)) added.push(`the ${what} ${n}`);
}

/** `{ added, broken, unclear }`, each a list of what changed. */
export function compare(was, is, replaced = {}) {
  const out = { added: [], broken: [], unclear: [] };
  core(was.core, is.core, out);
  launcher(was.shared, is.shared, replaced, out);
  return out;
}

/**
 * The version the code must carry: worked out, never chosen.
 *
 * `said` is version.json. What the last publication has decides: nothing changed, the same version;
 * something added, the next step; something broken, a new number, which needs `why` in version.json.
 * An unclear change counts as added when `judged` says why an older bundle is still served, and as
 * broken when it does not.
 */
export function versionFor(published, change, said) {
  if (!published) return { version: "1.0", stops: [] };
  const [number, step] = published.split(".").map(Number);
  const judged = said.judged ?? {};
  const open = change.unclear.filter((u) => !judged[u.at]);
  const stops = [...change.broken, ...open.map((u) => `${u.at} changed, and nobody said whether an older bundle is still served:\n    ${u.text}`)];
  if (stops.length) return said.why ? { version: `${number + 1}.0`, stops: [] } : { version: undefined, stops };
  return { version: change.added.length || change.unclear.length ? `${number}.${step + 1}` : published, stops: [] };
}
