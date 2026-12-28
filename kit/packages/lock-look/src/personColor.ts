// The color of a person's picture, which is also the gold's behind it, while no account keeps one: one of
// the approved ones (T205), by the account's id, so that it is the same each time and on each computer.

//
// Constants.
//

const COLORS = [
  "#3b82c4", "#c4503b", "#3faa5a", "#8b5cc4", "#c48a2f", "#2fa6a0", "#c43b86", "#5a6fd1", "#7a9a2f", "#b8632a", "#4a90a8", "#9c4ab0",
] as const;

//
// Color.
//

export const personColor = (id: string): string =>
  COLORS[[...id].reduce((sum, c) => (sum * 31 + c.codePointAt(0)!) % 65_521, 0) % COLORS.length]!;
