// The part of an example's file that the page shows: the lines between `// example:start` and
// `// example:end` when the file has them (scaffolding such as a fixture stays out of view),
// otherwise the whole file. Shared by the page and its test (apps/canvas/test/examples.test.mjs).

export const START = "// example:start";
export const END = "// example:end";

/** The shown region of a file's text, without the marker lines and the final line break. */
export function shown(text: string): string {
  const lines = text.replace(/\r\n/g, "\n").split("\n");
  const a = lines.findIndex((l) => l.trim() === START);
  const b = lines.findIndex((l) => l.trim() === END);
  const body = a >= 0 && b > a ? lines.slice(a + 1, b) : a >= 0 ? lines.slice(a + 1) : lines;
  while (body.length && !body[body.length - 1].trim()) body.pop();
  while (body.length && !body[0].trim()) body.shift();
  return body.join("\n");
}
