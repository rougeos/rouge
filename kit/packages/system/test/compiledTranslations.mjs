/** `translations` as a compiled file of gettext's, as msgfmt writes it: a head, the two tables, then the texts, each
 *  with a zero after it. For the names of the keyboard layouts (keyboardLayouts.test.mjs; the bar's typing_item.py). */
export function compiledTranslations(translations) {
  const pairs = [["", "Content-Type: text/plain; charset=UTF-8\n"], ...Object.entries(translations)].sort(([a], [b]) => (a < b ? -1 : 1));
  const tables = Buffer.alloc(28 + 16 * pairs.length);
  [0x950412de, 0, pairs.length, 28, 28 + 8 * pairs.length, 0, 0].forEach((n, i) => tables.writeUInt32LE(n, 4 * i));
  const texts = [];
  let at = tables.length;
  [0, 1].forEach(side => pairs.forEach((pair, i) => {
    const text = Buffer.from(`${pair[side]}\0`);
    tables.writeUInt32LE(text.length - 1, 28 + 8 * (side * pairs.length + i));
    tables.writeUInt32LE(at, 32 + 8 * (side * pairs.length + i));
    texts.push(text);
    at += text.length;
  }));
  return Buffer.concat([tables, ...texts]);
}
