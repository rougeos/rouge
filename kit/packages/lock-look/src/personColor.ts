// The color of a person's picture, which is also the gold's behind it, while no account keeps one: one of
// the approved ones (T205), by the sign-in name. The sign-in screen knows nothing else of a person that stays
// (T2398), and the same person has the same color there, on their own locked screen and on each computer.

//
// Constants.
//

const COLORS = [
  "#3b82c4", "#c4503b", "#3faa5a", "#8b5cc4", "#c48a2f", "#2fa6a0", "#c43b86", "#5a6fd1", "#7a9a2f", "#b8632a", "#4a90a8", "#9c4ab0",
] as const;

//
// Color.
//

export const personColor = (user: string): string =>
  COLORS[[...user].reduce((sum, c) => (sum * 31 + c.codePointAt(0)!) % 65_521, 0) % COLORS.length]!;
