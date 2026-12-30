// The Markdown a task's body uses, and only that (specs/14-task-board.md): headings, paragraphs,
// bullet and numbered lists, checklists, fenced code blocks, inline code, bold, italic, and links,
// which are shown as plain text with their address. Anything else is shown as the text it is.
// The result is a flat list of blocks for the details pane (markdown.tsx) to draw. No JSX: runs
// under plain Node for the unit tests.
import { stampSeconds } from "./parse.ts";

/** A run of text in one style. A link's text is followed by its address in parentheses. */
export interface Run {
  text: string;
  bold?: boolean;
  italic?: boolean;
  code?: boolean;
  /** Secondary text: the time at the start of a log line (withLogTimes). */
  muted?: boolean;
  /** A task's id that opens the task (withTaskLinks). */
  task?: string;
}

const TASK_ID = /\bT\d{3,}\b/g;

/** The blocks with each id of a task the board has (`T123`, as `isKnown` says) in a run of its
 *  own that names the task, outside code and headings; an id the board does not have stays
 *  text. The source is not changed. */
export function withTaskLinks(blocks: readonly Block[], isKnown: (tid: string) => boolean): Block[] {
  const split = (runs: readonly Run[]): Run[] => runs.flatMap((r) => {
    if (r.code || r.muted || r.task) return [r];
    const out: Run[] = [];
    let at = 0;
    for (const m of r.text.matchAll(TASK_ID)) {
      if (!isKnown(m[0])) continue;
      if (m.index > at) out.push({ ...r, text: r.text.slice(at, m.index) });
      out.push({ ...r, text: m[0], task: m[0] });
      at = m.index + m[0].length;
    }
    if (!out.length) return [r];
    if (at < r.text.length) out.push({ ...r, text: r.text.slice(at) });
    return out;
  });
  return blocks.map((b) => (b.kind === "paragraph" || b.kind === "item" ? { ...b, runs: split(b.runs) } : b));
}

const LOG_STAMP = /^(\d{4}-\d{2}-\d{2}T\d{2}:\d{2}Z)\s+/;

/** The blocks with each line of the Log section starting with its time as `time` writes it, in a
 *  run of its own, in place of the stamp (`- 2026-12-16T15:41Z started`). The file is not
 *  changed; a line whose stamp is not a real time is left as it is. */
export function withLogTimes(blocks: readonly Block[], time: (seconds: number) => string): Block[] {
  let inLog = false;
  return blocks.map((b) => {
    if (b.kind === "heading") {
      inLog = b.level === 2 && b.runs.map((r) => r.text).join("").trim().toLowerCase() === "log";
      return b;
    }
    if (!inLog || b.kind !== "item" || b.depth !== 0) return b;
    const first = b.runs[0];
    const m = first && !first.code ? LOG_STAMP.exec(first.text) : null;
    const at = m ? stampSeconds(m[1]!) : null;
    if (!first || !m || at == null) return b;
    const rest = first.text.slice(m[0].length);
    const runs: Run[] = [{ text: `${time(at)} `, muted: true }];
    if (rest) runs.push({ ...first, text: rest });
    return { ...b, runs: runs.concat(b.runs.slice(1)) };
  });
}

export type Block =
  | { kind: "heading"; level: number; runs: Run[] }
  | { kind: "paragraph"; runs: Run[] }
  /** A list item. `marker` is "•" or the number with its dot; `checked` is null when it is not a
   *  checklist item. `depth` counts levels of nesting from 0. */
  | { kind: "item"; marker: string; ordered: boolean; checked: boolean | null; depth: number; runs: Run[] }
  | { kind: "code"; text: string }
  | { kind: "rule" };

const FENCE = /^\s{0,3}(`{3,}|~{3,})/;
const HEADING = /^\s{0,3}(#{1,6})\s+(.*?)\s*#*\s*$/;
const ITEM = /^(\s*)([-*+]|\d{1,9}[.)])\s+(.*)$/;
const CHECK = /^\[([ xX])\]\s+(.*)$/;
const RULE = /^\s{0,3}([-*_])(\s*\1){2,}\s*$/;

export function parseMarkdown(src: string): Block[] {
  const lines = src.replace(/\r\n?/g, "\n").split("\n");
  const out: Block[] = [];
  let para: string[] = [];
  let item: { block: Extract<Block, { kind: "item" }>; text: string[]; indent: number } | null = null;

  const flush = () => {
    if (para.length) out.push({ kind: "paragraph", runs: parseInline(para.join(" ")) });
    para = [];
    if (item) {
      item.block.runs = parseInline(item.text.join(" "));
      out.push(item.block);
    }
    item = null;
  };

  for (let i = 0; i < lines.length; i++) {
    const line = lines[i]!;
    const fence = FENCE.exec(line);
    if (fence) {
      flush();
      const mark = fence[1]!;
      const body: string[] = [];
      i++;
      const closes = (l: string) => { const t = l.trim(); return t.length >= mark.length && t === mark[0]!.repeat(t.length) && l.length - l.trimStart().length <= 3; };
      while (i < lines.length && !closes(lines[i]!)) {
        body.push(lines[i]!);
        i++;
      }
      out.push({ kind: "code", text: body.join("\n") });
      continue;
    }
    if (!line.trim()) { flush(); continue; }
    const h = HEADING.exec(line);
    if (h) { flush(); out.push({ kind: "heading", level: h[1]!.length, runs: parseInline(h[2]!) }); continue; }
    if (RULE.test(line) && !item) { flush(); out.push({ kind: "rule" }); continue; }
    const it = ITEM.exec(line);
    if (it) {
      flush();
      const indent = it[1]!.replace(/\t/g, "    ").length;
      const ordered = /\d/.test(it[2]!);
      let text = it[3]!;
      let checked: boolean | null = null;
      const c = CHECK.exec(text);
      if (c) { checked = c[1] !== " "; text = c[2]!; }
      item = {
        block: { kind: "item", marker: ordered ? it[2]!.replace(")", ".") : "•", ordered, checked, depth: Math.min(4, Math.floor(indent / 2)), runs: [] },
        text: [text.trim()], indent,
      };
      continue;
    }
    // A line that goes on: the item's (when it is indented under it, or lazily), or the paragraph's.
    if (item) { item.text.push(line.trim()); continue; }
    para.push(line.trim());
  }
  flush();
  return out;
}

/** Inline code, bold, italic and links, as runs. Markers that do not close are text. */
export function parseInline(src: string): Run[] {
  const runs: Run[] = [];
  const push = (text: string, style: Omit<Run, "text">) => {
    if (!text) return;
    const last = runs[runs.length - 1];
    if (last && !!last.bold === !!style.bold && !!last.italic === !!style.italic && !!last.code === !!style.code) last.text += text;
    else runs.push({ text, ...(style.bold ? { bold: true } : {}), ...(style.italic ? { italic: true } : {}), ...(style.code ? { code: true } : {}) });
  };
  const walk = (s: string, style: { bold?: boolean; italic?: boolean }) => {
    let i = 0;
    let plain = "";
    const emit = () => { push(plain, style); plain = ""; };
    while (i < s.length) {
      const c = s[i]!;
      if (c === "\\" && i + 1 < s.length && /[\\`*_[\]()<>#!-]/.test(s[i + 1]!)) { plain += s[i + 1]; i += 2; continue; }
      if (c === "`") {
        let n = 1;
        while (s[i + n] === "`") n++;
        const ticks = "`".repeat(n);
        const end = s.indexOf(ticks, i + n);
        if (end > 0) {
          emit();
          let code = s.slice(i + n, end);
          if (code.startsWith(" ") && code.endsWith(" ") && code.trim()) code = code.slice(1, -1);
          push(code, { ...style, code: true });
          i = end + n;
          continue;
        }
        plain += ticks; i += n; continue;
      }
      if (c === "*" || c === "_") {
        const dbl = s[i + 1] === c;
        const mark = dbl ? c + c : c;
        // `_` only at a word's edge, so snake_case stays as it is.
        const opens = s[i + mark.length] !== undefined && s[i + mark.length] !== " " && (c === "*" || i === 0 || !/\w/.test(s[i - 1]!));
        if (opens) {
          let end = -1;
          for (let j = i + mark.length + 1; j <= s.length - mark.length; j++) {
            if (s.startsWith(mark, j) && s[j - 1] !== " " && (mark.length === 2 || s[j + 1] !== c) && (c === "*" || j + mark.length >= s.length || !/\w/.test(s[j + mark.length]!))) { end = j; break; }
          }
          // A closing run longer than the mark ends with it (`***x***`: the bold closes last).
          if (end > 0 && dbl) while (s[end + mark.length] === c) end++;
          if (end > 0) {
            emit();
            walk(s.slice(i + mark.length, end), dbl ? { ...style, bold: true } : { ...style, italic: true });
            i = end + mark.length;
            continue;
          }
        }
        plain += mark; i += mark.length; continue;
      }
      if (c === "[") {
        const m = /^\[([^\]]*)\]\(([^)\s]+)(?:\s+"[^"]*")?\)/.exec(s.slice(i));
        if (m) {
          emit();
          walk(m[1]!, style);
          push(m[1] === m[2] ? "" : m[1] ? ` (${m[2]})` : m[2]!, style);
          i += m[0].length;
          continue;
        }
      }
      if (c === "<") {
        const m = /^<((?:https?|mailto):[^>\s]+)>/.exec(s.slice(i));
        if (m) { plain += m[1]; i += m[0].length; continue; }
      }
      plain += c; i++;
    }
    emit();
  };
  walk(src, {});
  return runs;
}

/** The body's blocks as plain text, for search (no markers). */
export function plainText(blocks: readonly Block[]): string {
  return blocks.map((b) => (b.kind === "code" ? b.text : b.kind === "rule" ? "" : b.runs.map((r) => r.text).join(""))).join("\n");
}
