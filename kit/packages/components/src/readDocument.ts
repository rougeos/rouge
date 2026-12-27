// What a document holds, for an app that shows it outside its editor (documentEditor.tsx): a list of
// notes, a search, an export. The editor's string has marks and backslashes that are the editor's
// to write, so nobody else reads them: this gives the title and the lines without them. And the way
// in, for an app that has a title and a text of its own: plainDocument. Both do as the editor does
// (crates/core/src/document.rs); they are held to it by the same cases
// (crates/core/tests/document-lines.json).

/** One line under a document's title. `level` is how deep an item is in its list, 0 to 3, and
 *  `number` the number it shows. */
export type DocumentLine =
  | { readonly kind: "text"; readonly text: string }
  | { readonly kind: "bullet"; readonly level: number; readonly text: string }
  | { readonly kind: "number"; readonly level: number; readonly number: number; readonly text: string }
  | { readonly kind: "task"; readonly level: number; readonly isDone: boolean; readonly text: string };

export interface DocumentContent {
  /** Its first line; empty when that line is. */
  readonly title: string;
  /** What is under the title, as the editor shows it: a line break between two lines, no marks. */
  readonly text: string;
  /** The same lines, each with what it is. */
  readonly lines: readonly DocumentLine[];
}

const MARK = /^((?:  ){0,3})(?:- \[([ x])\] |(\d{1,9})\. |- )/;
// Text that would be read as an item has one more backslash before it, the editor's; any other
// backslash is text.
const LIKE_ITEM = /^\\*(?:  ){0,3}(?:- |\d{1,9}\. )/;
const ESCAPED_BULLET = /^\\+\[[ x]\] /;

/** The title, the text and the lines of a DocumentEditor's `value`. */
export function readDocument(value: string): DocumentContent {
  const [title = "", ...rest] = value.split("\n");
  const lines = rest.map(readLine);
  return { title, text: lines.map(line => line.text).join("\n"), lines };
}

/** The `value` of a DocumentEditor that shows this title and this text just as they are: each line
 *  is text, also one that looks like a list's item. `readDocument` gives the same two back. A title
 *  is one line, so a line break in it becomes a space, as in a one-line field. */
export function plainDocument({ title, text }: Pick<DocumentContent, "title" | "text">): string {
  const first = title.replaceAll("\n", " ");
  if (!text) {
    return first;
  }
  return [first, ...text.split("\n").map(line => (LIKE_ITEM.test(line) ? `\\${line}` : line))].join("\n");
}

function readLine(line: string): DocumentLine {
  const mark = MARK.exec(line);
  if (!mark) {
    return { kind: "text", text: LIKE_ITEM.test(line) ? line.slice(1) : line };
  }
  const [{ length }, indent = "", box, number] = mark;
  const level = indent.length / 2;
  const text = line.slice(length);
  if (box) {
    return { kind: "task", level, isDone: box === "x", text };
  }
  if (number) {
    return { kind: "number", level, number: Number(number), text };
  }
  return { kind: "bullet", level, text: ESCAPED_BULLET.test(text) ? text.slice(1) : text };
}
