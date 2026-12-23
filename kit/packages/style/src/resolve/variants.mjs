// The variants of a class (`dark:`, `hover:`, `placeholder:` …): which ones we map, their nesting
// order, the properties a state may change, and the split of a class into variants and utility
// (resolve.mjs).

/** Variant name -> path in the style object. */
export const VARIANTS = {
  dark: "dark",
  // The window is not the active one (its selection shows in grey): resolved by the backend, as dark.
  inactive: "inactive",
  // What is behind the window shows through it (the platform blurs it behind the window's
  // material): resolved by the backend, as dark.
  translucent: "translucent",
  sm: "sm", md: "md", lg: "lg", xl: "xl", "2xl": "xxl",
  disabled: "disabled", "aria-disabled": "disabled",
  open: "open", "aria-expanded": "open",
  checked: "checked", "aria-checked": "checked",
  selected: "selected", "aria-selected": "selected",
  highlighted: "highlighted",
  invalid: "invalid", "aria-invalid": "invalid",
  hover: "hover", "group-hover": "hover",
  active: "press",
  "group-active": "group_press",
  "adjacent-active": "adjacent_press",
  "group-focus-visible": "group_focus_visible",
  focus: "focus",
  "focus-visible": "focus_visible",
  placeholder: "placeholder",
  selection: "selection",
};
/** Nesting order of a path, outermost first: as Tailwind's CSS applies them, later wins. */
export const RANK = { dark: 0, inactive: 0, translucent: 0, sm: 1, md: 1, lg: 1, xl: 1, xxl: 1, open: 2, checked: 2, selected: 2, highlighted: 2, invalid: 2, disabled: 2, hover: 3, press: 3, group_press: 3, adjacent_press: 3, group_focus_visible: 3, focus: 3, focus_visible: 3, placeholder: 4, selection: 4 };
/** Pseudo-element variants of a text field: the one property each may set, and where it goes. */
export const PSEUDO = { placeholder: ["color", "ph"], selection: ["fill", "sel"] };
/** What each interaction state can change: the backend paints these without rebuilding the node. */
export const STATE_PROPS = {
  hover: new Set(["fill", "bc", "scale"]),
  press: new Set(["fill", "bc", "scale", "color", "off"]),
  group_press: new Set(["fill", "bc"]),
  adjacent_press: new Set(["fill", "bc"]),
  group_focus_visible: new Set(["ring"]),
  focus: new Set(["fill", "bc", "ring"]),
  focus_visible: new Set(["ring"]),
};
/** Every nested key of a style object. */
export const NESTED = new Set(["hover", "press", "group_press", "adjacent_press", "group_focus_visible", "focus", "focus_visible", "open", "checked", "selected", "highlighted", "invalid", "disabled", "dark", "inactive", "translucent", "sm", "md", "lg", "xl", "xxl"]);

export function variantError(v) {
  if (v === "focus-within") return "a descendant's focus is not available; style the focused element itself";
  if (v.startsWith("peer")) return "peer-* variants are not mapped; a neighbour's press is adjacent-active:";
  if (v.startsWith("group-")) return "only group-hover, group-active and group-focus-visible are mapped";
  if (["first", "last", "odd", "even", "only"].includes(v)) return "structural variants (first:, odd: ...) are not mapped; use the index in code";
  if (["before", "after", "marker", "file"].includes(v)) return "pseudo-elements";
  if (["motion-safe", "motion-reduce"].includes(v)) return "reduced motion is applied by the platform";
  if (v === "starting" || v.startsWith("data-")) return "enter and exit styles are our enter-* and exit-* classes";
  return "this variant is not mapped";
}

/** Split `dark:hover:bg-[a:b]` on colons outside brackets. */
export function splitVariants(cls) {
  const parts = [];
  let depth = 0, cur = "";
  for (const ch of cls) {
    if (ch === "[" || ch === "(") depth++;
    else if (ch === "]" || ch === ")") depth--;
    if (ch === ":" && depth === 0) { parts.push(cur); cur = ""; } else cur += ch;
  }
  parts.push(cur);
  return { variants: parts.slice(0, -1), utility: parts[parts.length - 1] };
}
