// Text (components.md, section 0).
import { tiwi } from "@rouge-kit/style";

//
// Style.
//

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
