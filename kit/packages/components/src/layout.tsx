// Foundations: Row, Column and Text (components.md, section 0).
import { tiwi } from "@rouge-kit/style";

/** Children side by side. May shrink below its content's width, so a long child never pushes it wider than its space. */
export const Row = tiwi.view`
  flex flex-row min-w-0
  ${{
    align: { start: "items-start", center: "items-center", end: "items-end", baseline: "items-baseline", stretch: "items-stretch" },
    gap: { "0": "gap-0", "1": "gap-1", "1.5": "gap-1.5", "2": "gap-2", "3": "gap-3", "4": "gap-4", "6": "gap-6" },
    $defaultVariants: { align: "center" },
  }}
`;

/** Children stacked. May shrink below its content's width. */
export const Column = tiwi.view`
  flex flex-col min-w-0
  ${{
    align: { start: "items-start", center: "items-center", end: "items-end", stretch: "items-stretch" },
    gap: { "0": "gap-0", "1": "gap-1", "1.5": "gap-1.5", "2": "gap-2", "3": "gap-3", "4": "gap-4", "6": "gap-6" },
    $defaultVariants: { align: "stretch" },
  }}
`;

/**
 * Text: 13 / 18 primary ink by default, not selectable. `$size` walks the ladder (tokens.md),
 * `$tone` the ink roles, `$truncate` keeps it to one line with an ellipsis. There is no optical
 * nudge: Inter's capitals centre in the line box already (kit/design/tokens.md).
 */
export const Text = tiwi.text`
  ${{
    size: {
      xs: "text-xs",
      sm: "text-sm",
      base: "text-base",
      lg: "text-lg",
      xl: "text-xl",
    },
    tone: {
      primary: "text-primary",
      secondary: "text-secondary",
      tertiary: "text-tertiary",
      "primary-solid": "text-primary-solid",
      "secondary-solid": "text-secondary-solid",
      danger: "text-danger",
      inherit: "",
    },
    weight: { normal: "font-normal", medium: "font-medium", semibold: "font-semibold" },
    mono: "font-mono",
    truncate: "truncate",
    $defaultVariants: { size: "xs", tone: "primary" },
  }}
`;
