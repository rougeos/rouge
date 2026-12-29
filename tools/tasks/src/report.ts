// Reading a coordinator's report of a day (reports/README.md): one file a day and an area,
// `reports/<date>/<area>.md`, with a block of fields at the top (date, area, coordinator) and
// Markdown after it. The file's place says which day and which area it is; the fields are read
// against it. A report whose fields are missing or wrong is still shown, as written, with what is
// wrong: a report is read by a person, and hiding one for a typo would hide the day. No JSX: runs
// under plain Node for the unit tests.
import { t } from "@rouge-kit/intl";
import { dateSeconds } from "./parse.ts";

export interface Report {
  /** `2026-12-21`, from the folder's name. */
  day: string;
  /** `kit`, from the file's name. */
  area: string;
  /** The `coordinator` field, or null. */
  coordinator: string | null;
  /** The Markdown after the block of fields (the whole file when it has none), without a
   *  level-one heading on its first line (`# Kit, 2026-12-21`: the app draws the area and the
   *  day itself). */
  body: string;
  /** What is wrong with the fields, in a sentence, or null. */
  problem: string | null;
}

const PATH_RE = /^(\d{4}-\d{2}-\d{2})\/([a-z0-9][a-z0-9-]*)\.md$/;
const KEY_RE = /^([a-z][a-z-]*):(?: (.*))?$/;

/** The day and the area of a path inside the reports folder (`2026-12-21/kit.md`), or null for
 *  any other file (the folder's README, a hidden or temporary file, a file in no day's folder). */
export function reportPlace(path: string): { day: string; area: string } | null {
  const m = PATH_RE.exec(path);
  if (!m || dateSeconds(m[1]!) == null) return null;
  return { day: m[1]!, area: m[2]! };
}

export function parseReport(day: string, area: string, text: string): Report {
  const lines = text.replace(/\r\n?/g, "\n").split("\n");
  const close = lines[0] === "---" ? lines.indexOf("---", 1) : -1;
  if (close < 0) {
    const problem = lines[0] === "---"
      ? t.string`The block of fields has no closing “---” line.`
      : t.string`The report has no block of fields at the top.`;
    return { day, area, coordinator: null, body: withoutTitle(text), problem };
  }
  const fields = new Map<string, string>();
  let problem: string | null = null;
  for (let i = 1; i < close; i++) {
    const m = KEY_RE.exec(lines[i]!);
    const line = i + 1;
    if (!m) {
      problem ??= t.string`Line ${line} is not “key: value”.`;
      continue;
    }
    fields.set(m[1]!, (m[2] ?? "").trim());
  }
  const date = fields.get("date");
  const named = fields.get("area");
  if (problem == null) {
    if (!date) problem = t.string`The field “date” is missing.`;
    else if (date !== day) problem = t.string`Its date, ${date}, is not the day of its folder.`;
    else if (!named) problem = t.string`The field “area” is missing.`;
    else if (named !== area) problem = t.string`Its area, ${named}, is not the area of its file’s name.`;
  }
  return { day, area, coordinator: fields.get("coordinator") || null, body: withoutTitle(lines.slice(close + 1).join("\n")), problem };
}

/** The body without its first line when that line is a level-one heading (`# Kit, 2026-12-21`):
 *  the app shows the area and the day above every report. */
function withoutTitle(body: string): string {
  const m = /^\s*# [^\n]*(\n|$)/.exec(body);
  return m ? body.slice(m[0].length) : body;
}
