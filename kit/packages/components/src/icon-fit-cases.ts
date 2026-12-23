// What the scale-1 icon comparison shows and measures (T041): the icons, and the sizes and
// strokes the controls draw icons at (scale.ts, the IconContext providers and the fixed sizes
// in Sidebar, List, Table, fields, toggles and Window).

/** A dozen icons: straight stems, diagonals, circles, and the filled twins of the shapes. */
export const COMPARED = [
  "plus", "x", "check", "chevronRight", "panelLeft", "folder", "calendar", "file",
  "trash", "search", "circle", "star", "messageCircle", "house",
] as const;

/** The strips "as drawn": icons with a line on the center (where fitting a 1 px line puts it half
 *  a pixel off), the chevrons, arrows and x that mixed leaves as today, controls without a center
 *  line, and a few dense ones that 2 px lines crowd. */
export const STRIP = [
  "plus", "minus", "x", "check", "chevronUp", "chevronDown", "chevronLeft", "chevronRight",
  "arrowUp", "arrowDown", "arrowLeft", "arrowRight", "circlePlus", "squarePlus", "gripVertical",
  "gripHorizontal", "menu", "equal", "divide",
  "folder", "calendar", "trash", "panelLeft", "circle", "search",
  "server", "fileText", "layoutGrid", "creditCard", "archive",
] as const;

/** Device sizes (at scale 1, points are pixels) and outline strokes (grid units) in use. */
export const SIZES: { px: number; stroke: number; use: string }[] = [
  { px: 16, stroke: 1.75, use: "list, table, sidebar rows; large controls" },
  { px: 16, stroke: 2, use: "table sort indicator" },
  { px: 14, stroke: 1.75, use: "regular controls, menus, sidebar actions" },
  { px: 14, stroke: 2.5, use: "a chosen option's check (Tasks)" },
  { px: 12, stroke: 1.75, use: "small controls" },
  { px: 12, stroke: 2, use: "sidebar disclosure chevron" },
  { px: 12, stroke: 3, use: "a regular checkbox's check" },
  { px: 10, stroke: 3, use: "a small checkbox's check" },
  { px: 8, stroke: 3, use: "a search field's clear button" },
];
