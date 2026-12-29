// Reading a task file (specs/14-task-board.md, "The file"): the block of fields at the top, kept
// strict so it needs no YAML library, and the body's sections. The same rules as tools/task. A file
// whose fields cannot be read is a broken task, shown with what is wrong, never hidden. No JSX:
// runs under plain Node for the unit tests.
import { t } from "@rouge-kit/intl";

export type Status = "queued" | "in-progress" | "done";
export const STATUSES: readonly Status[] = ["queued", "in-progress", "done"];

export interface Task {
  /** `T012`. */
  id: string;
  /** 12. */
  num: number;
  title: string;
  status: Status;
  owner: string;
  area: string;
  /** `YYYY-MM-DD`. */
  created: string;
  /** `YYYY-MM-DDTHH:MMZ`. */
  updated: string;
  /** Seconds since the epoch of `updated`. */
  updatedAt: number;
  blocked: string | null;
  /** `the owner` while the task waits for the owner's answer (D78); null otherwise. */
  waiting: string | null;
  parent: string | null;
  /** On the critical path (`priority: high`, set by the lead coordinator): listed first. Never
   *  once done, which keeps the field as history only. */
  isPriority: boolean;
  /** What the details' button opens for a design round (`canvas <branch>: <titles>` or `page <name>`;
   *  preview.ts reads it), or null. */
  preview: string | null;
  /** The number of the thread's last iteration while nothing came after it but the agent's states:
   *  something new is on screen for the owner to look at (specs/14-task-board.md, "Previews and
   *  the thread"); null otherwise. */
  look: number | null;
  /** When the task was marked done: its last `done` log line, else `updated` (seconds). */
  doneAt: number | null;
  /** When it was put in the owner's inbox: its last `asked:` (or, before `ask`, `blocked:`) log
   *  line or its thread's last iteration, whichever is later, else `updated` (seconds). */
  askedAt: number;
  /** Everything after the block of fields. */
  body: string;
}

export type Parsed = { ok: true; task: Task } | { ok: false; error: string };

/** A task file's name: `T<number>-<slug>.md` (the slug may be left out). */
export const NAME_RE = /^T(\d+)(?:-[A-Za-z0-9][A-Za-z0-9-]*)?\.md$/;
const KEY_RE = /^([a-z][a-z-]*):(?: (.*))?$/;
const ID_RE = /^T\d+$/;
const DATE_RE = /^(\d{4})-(\d{2})-(\d{2})$/;
const STAMP_RE = /^(\d{4})-(\d{2})-(\d{2})T(\d{2}):(\d{2})Z$/;
const REQUIRED = ["id", "title", "status", "owner", "area", "created", "updated"] as const;

/** The folder's list of areas (D78), read by itself, not a task. */
export const AREAS_FILE = "areas.md";

/** Whether a folder entry is shown as a task: Markdown files other than the folder's README and
 *  its list of areas, and no hidden or temporary files (tools/task writes `.task-*.tmp` and
 *  renames it into place). */
export function isTaskFileName(name: string): boolean {
  return name.endsWith(".md") && !name.startsWith(".") && name !== "README.md" && name !== AREAS_FILE;
}

/** Seconds since the epoch for `YYYY-MM-DD`, or null if it is not a real date. */
export function dateSeconds(s: string): number | null {
  const m = DATE_RE.exec(s);
  if (!m) return null;
  const ms = Date.UTC(+m[1]!, +m[2]! - 1, +m[3]!);
  const d = new Date(ms);
  if (d.getUTCFullYear() !== +m[1]! || d.getUTCMonth() !== +m[2]! - 1 || d.getUTCDate() !== +m[3]!) return null;
  return ms / 1000;
}

/** Seconds since the epoch for `YYYY-MM-DDTHH:MMZ`, or null if it is not a real time. */
export function stampSeconds(s: string): number | null {
  const m = STAMP_RE.exec(s);
  if (!m) return null;
  const day = dateSeconds(`${m[1]}-${m[2]}-${m[3]}`);
  const h = +m[4]!, min = +m[5]!;
  if (day == null || h > 23 || min > 59) return null;
  return day + h * 3600 + min * 60;
}

export function parseTask(name: string, text: string): Parsed {
  const fail = (error: string): Parsed => ({ ok: false, error });
  const nameMatch = NAME_RE.exec(name);
  if (!nameMatch) return fail(t.string`The name is not T<number>-<short-name>.md.`);
  const lines = text.split(/\r?\n/);
  if (lines[0] !== "---") return fail(t.string`The file does not start with a “---” line.`);
  const close = lines.indexOf("---", 1);
  if (close < 0) return fail(t.string`The block of fields has no closing “---” line.`);
  const fields = new Map<string, string>();
  for (let i = 1; i < close; i++) {
    const m = KEY_RE.exec(lines[i]!);
    const line = i + 1;
    if (!m) return fail(t.string`Line ${line} is not “key: value”.`);
    const field = m[1]!;
    if (fields.has(field)) return fail(t.string`The field “${field}” appears twice.`);
    fields.set(m[1]!, (m[2] ?? "").trim());
  }
  for (const field of REQUIRED) {
    if (!fields.has(field)) return fail(t.string`The field “${field}” is missing.`);
    if (!fields.get(field)) return fail(t.string`The field “${field}” is empty.`);
  }
  const id = fields.get("id")!;
  if (!ID_RE.test(id)) return fail(t.string`The id “${id}” is not T and a number.`);
  if (id !== name.replace(/\.md$/, "").split("-")[0]) return fail(t.string`The id ${id} does not match the file’s name.`);
  const status = fields.get("status")!;
  if (!(STATUSES as readonly string[]).includes(status)) return fail(t.string`The status “${status}” is not queued, in-progress or done.`);
  const created = fields.get("created")!;
  if (dateSeconds(created) == null) return fail(t.string`“created: ${created}” is not a date (YYYY-MM-DD).`);
  const updated = fields.get("updated")!;
  const updatedAt = stampSeconds(updated);
  if (updatedAt == null) return fail(t.string`“updated: ${updated}” is not a time (YYYY-MM-DDTHH:MMZ).`);
  const parent = fields.get("parent") || null;
  if (parent != null && !ID_RE.test(parent)) return fail(t.string`The parent “${parent}” is not a task id.`);
  const body = lines.slice(close + 1).join("\n");
  const s = status as Status;
  return {
    ok: true,
    task: {
      id, num: Number(id.slice(1)), title: fields.get("title")!, status: s, owner: fields.get("owner")!,
      area: fields.get("area")!, created, updated, updatedAt, blocked: fields.get("blocked") || null, waiting: fields.get("waiting") || null, parent,
      isPriority: fields.get("priority") === "high" && s !== "done",
      preview: fields.get("preview") || null, look: lookAt(threadOf(body)),
      doneAt: s === "done" ? (lastDoneLine(body) ?? updatedAt) : null,
      askedAt: latest(lastLine(body, /^- (\d{4}-\d{2}-\d{2}T\d{2}:\d{2}Z) (?:asked|blocked):/gm),
        lastLine(threadOf(body), /^- (\d{4}-\d{2}-\d{2}T\d{2}:\d{2}Z) agent, iteration \d+: /gm)) ?? updatedAt, body,
    },
  };
}

function latest(a: number | null, b: number | null): number | null {
  return a == null ? b : b == null ? a : Math.max(a, b);
}

/** The text of the body's `## Thread` section, or "" (thread.ts reads it whole, fences included). */
function threadOf(body: string): string {
  const m = /^## Thread\s*$/m.exec(body);
  if (!m) return "";
  const rest = body.slice(m.index + m[0].length);
  const next = /^## /m.exec(rest);
  return next ? rest.slice(0, next.index) : rest;
}

/** The thread's last iteration, while only the agent's states came after it (thread.ts reads the
 *  whole thread; this is what the list needs). */
function lookAt(body: string): number | null {
  let look: number | null = null;
  for (const m of body.matchAll(/^- \S+ (owner|agent)(?:, (state|iteration (\d+)))?: /gm)) {
    if (m[3] != null) look = Number(m[3]);
    else if (m[2] !== "state") look = null;
  }
  return look;
}

function lastLine(body: string, re: RegExp): number | null {
  let at: number | null = null;
  for (const m of body.matchAll(re)) at = stampSeconds(m[1]!) ?? at;
  return at;
}

export interface Area {
  /** `kit`. */
  id: string;
  /** `Kit`. */
  name: string;
  coordinator: string;
}

const AREA_LINE = /^- ([a-z0-9][a-z0-9-]*): ([^;]+?); coordinator: (.+?)\s*$/;

/** The areas of a folder's `areas.md` (D78), one per `- id: Name; coordinator: role` line, in
 *  the file's order; other lines (headings, prose, a fenced block) and malformed ones are left
 *  out, as tools/task reads it (its validate reports the malformed ones). */
export function parseAreas(text: string): Area[] {
  const out: Area[] = [];
  let fence = false;
  for (const line of text.split(/\r?\n/)) {
    if (/^\s*(```|~~~)/.test(line)) fence = !fence;
    if (fence || !line.startsWith("- ")) continue;
    const m = AREA_LINE.exec(line);
    if (m && !out.some((a) => a.id === m[1])) out.push({ id: m[1]!, name: m[2]!.trim(), coordinator: m[3]!.trim() });
  }
  return out;
}

/** The time of the last `- <time> done` line of the body's log, in seconds. */
function lastDoneLine(body: string): number | null {
  let at: number | null = null;
  for (const m of body.matchAll(/^- (\d{4}-\d{2}-\d{2}T\d{2}:\d{2}Z) done\b/gm)) at = stampSeconds(m[1]!) ?? at;
  return at;
}
