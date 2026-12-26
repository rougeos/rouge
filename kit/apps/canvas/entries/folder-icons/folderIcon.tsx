// One drawing of the folder's design round (T1128), its parts in the colors of the accent chosen.
// The shades are the accent mixed with black in Oklab, as the tokens `accent-active` (30%) are, so any
// accent gives them. Our icon element draws one color at two strengths, so a drawing with more is
// several icons over each other here.
import { type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { type Drawing, type Part, type Size } from "./drawings.ts";

//
// Types.
//

export type Accent = "yellow" | "blue";

type Color = "quiet" | "sheet" | `${Accent}${"" | "Shade" | "Deep" | "Ink"}`;

//
// Props.
//

interface FolderIconProps {
  readonly drawing: Drawing;
  readonly size: Size;
  readonly accent: Accent;
  readonly isDocument: boolean;
  readonly isSelected: boolean;
}

//
// Style.
//

const Box = tiwi.view`
  shrink-0

  ${{
    size: {
      s16: `
        w-[16px]
        h-[16px]
      `,
      s64: `
        w-[64px]
        h-[64px]
      `,
      s96: `
        w-[96px]
        h-[96px]
      `,
    },
  }}
`;

const Shape = tiwi.icon`
  absolute
  inset-0

  ${{
    size: {
      s16: `
        w-[16px]
        h-[16px]
      `,
      s64: `
        w-[64px]
        h-[64px]
      `,
      s96: `
        w-[96px]
        h-[96px]
      `,
    },
    strength: {
      ink: ``,
      faint: `opacity-30`,
      back: ``,
      farSheet: `opacity-70`,
      sheet: ``,
      writing: `opacity-60`,
      front: ``,
    },
    color: {
      quiet: `text-secondary`,
      sheet: `text-white`,
      yellow: `text-accent`,
      yellowShade: `text-accent-active`,
      yellowDeep: `
        text-[#432f00]
        dark:text-[#392100]
      `,
      yellowInk: `text-accent-ink`,
      blue: `
        text-[#2b7fff]
        dark:text-[#155dfc]
      `,
      blueShade: `
        text-[#164c9e]
        dark:text-[#08379c]
      `,
      blueDeep: `
        text-[#051f48]
        dark:text-[#021447]
      `,
      blueInk: `text-white`,
    },
  }}
`;

//
// Component.
//

export const FolderIcon: FC<FolderIconProps> = props => {
  const { drawing, size, accent, isDocument, isSelected } = props;

  const rest = isDocument ? "quiet" : accent;
  const colors: Readonly<Record<Part, Color>> = {
    ink: isSelected ? `${accent}Ink` : rest,
    faint: isSelected ? `${accent}Ink` : rest,
    back: isSelected ? `${accent}Deep` : `${accent}Shade`,
    farSheet: "sheet",
    sheet: "sheet",
    writing: `${accent}Shade`,
    front: isSelected ? `${accent}Shade` : accent,
  };

  return (
    <Box $size={`s${size}`}>
      {drawing[size].map(([part, path]) => (
        <Shape
          key={part}
          $size={`s${size}`}
          $strength={part}
          $color={colors[part]}
          glyph={{ v: size, o: "", f: path }}
          filled
          stroke={1}
          role="none"
        />
      ))}
    </Box>
  );
};
