// A question for the owner in a task's body (T036, D78): a `## Choice` section (the question, the
// options as a numbered list counted from 1, an optional `Lean: N` line; no options for an open
// question) and an `## Answer` section (one dated line per answer, the last one counts). A task
// may ask more than once: the sections hold the latest question, the log the earlier ones. The same rules as tools/task, which writes both. The
// details pane draws them as a form, not as Markdown; a section that does not follow the rules is
// left in the body and drawn as the text it is. No JSX: runs under plain Node for the unit tests.
import { stampSeconds } from "./parse.ts";

export interface ChoiceOption {
  n: number;
  text: string;
}

export interface ChoiceAnswer {
  /** Seconds since the epoch. */
  at: number;
  /** The option chosen, or null for a written answer. */
  option: number | null;
  /** What the line says after `option N: ` or `wrote: `. */
  text: string;
  /** The note written with a chosen option (`option N: <option>; <note>`), if any. */
  note: string | null;
}

export interface Choice {
  /** The question as written: its lines joined by a newline, an empty line between paragraphs. */
  question: string;
  /** None for an open question, answered in writing. */
  options: ChoiceOption[];
  lean: number | null;
  answers: ChoiceAnswer[];
}

const HEADING = /^## (.+?)\s*$/;
const FENCE = /^\s*(```|~~~)/;
const OPTION = /^(\d+)\. (.+)$/;
const LEAN = /^Lean: (\d+)$/;
const ANSWER = /^- (\S+) (?:option (\d+): (.+)|wrote: (.+))$/;

interface Section {
  title: string;
  start: number;
  end: number;
}

function sections(lines: readonly string[]): Section[] {
  const out: Section[] = [];
  let fence = false;
  lines.forEach((line, i) => {
    if (FENCE.test(line)) fence = !fence;
    else if (!fence) {
      const m = HEADING.exec(line);
      if (m) out.push({ title: m[1]!.toLowerCase(), start: i, end: lines.length });
    }
  });
  out.forEach((s, j) => (s.end = out[j + 1]?.start ?? lines.length));
  return out;
}

function readChoice(lines: readonly string[], s: Section): Omit<Choice, "answers"> | null {
  const question: string[] = [];
  const options: ChoiceOption[] = [];
  let lean: number | null = null;
  for (let i = s.start + 1; i < s.end; i++) {
    const line = lines[i]!;
    if (!line.trim()) {
      // An empty line between two lines of the question is a break between paragraphs.
      if (question.length && question.at(-1) !== "" && !options.length && lean == null) question.push("");
      continue;
    }
    const l = LEAN.exec(line);
    const o = OPTION.exec(line);
    if (l) {
      if (lean != null) return null;
      lean = Number(l[1]);
    } else if (o) {
      if (lean != null || Number(o[1]) !== options.length + 1) return null;
      options.push({ n: Number(o[1]), text: o[2]!.trim() });
    } else if (options.length || lean != null) return null;
    else question.push(line.trim());
  }
  while (question.at(-1) === "") question.pop();
  // An open question has no options; a choice has two or more.
  if (!question.length || options.length === 1) return null;
  if (lean != null && !options.some((o) => o.n === lean)) return null;
  return { question: question.join("\n"), options, lean };
}

function readAnswers(lines: readonly string[], s: Section, options: readonly ChoiceOption[]): ChoiceAnswer[] | null {
  const count = options.length;
  const out: ChoiceAnswer[] = [];
  for (let i = s.start + 1; i < s.end; i++) {
    const line = lines[i]!;
    if (!line.trim()) continue;
    const m = ANSWER.exec(line);
    const at = m ? stampSeconds(m[1]!) : null;
    if (!m || at == null) return null;
    const option = m[2] != null ? Number(m[2]) : null;
    if (option != null && (option < 1 || option > count)) return null;
    const text = (m[3] ?? m[4])!.trim();
    const picked = option != null ? options[option - 1]!.text : null;
    const note = picked != null && text.startsWith(`${picked}; `) ? text.slice(picked.length + 2).trim() || null : null;
    out.push({ at, option, text, note });
  }
  return out;
}

/** The body without its Choice and Answer sections, and the choice they hold; the body as it is
 *  and no choice when there is none or it does not follow the rules. */
export function splitChoice(body: string): { body: string; choice: Choice | null } {
  const lines = body.split(/\r?\n/);
  const secs = sections(lines);
  const c = secs.find((s) => s.title === "choice");
  const a = secs.find((s) => s.title === "answer");
  if (!c) return { body, choice: null };
  const choice = readChoice(lines, c);
  const answers = choice && (a ? readAnswers(lines, a, choice.options) : []);
  if (!choice || !answers) return { body, choice: null };
  const drop = new Set<number>();
  for (const s of a ? [c, a] : [c]) for (let i = s.start; i < s.end; i++) drop.add(i);
  return { body: lines.filter((_, i) => !drop.has(i)).join("\n"), choice: { ...choice, answers } };
}

/** The answer that counts: the last line of the Answer section. */
export function lastAnswer(c: Choice): ChoiceAnswer | null {
  return c.answers[c.answers.length - 1] ?? null;
}

/** Writes an answer for a task; rejects with a one-line reason. */
export type Answerer = (tid: string, answer: { option?: number; text?: string }) => Promise<void>;
