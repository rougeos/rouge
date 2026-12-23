// One emoji drawn outside the grid (T616): at the panel's foot and among its tones. With the font,
// or, for a picture that must hold no maker's emoji artwork, a stand-in: the first letter of its
// name in a circle (and its tone's number), as the grid draws it.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Row } from "@rouge-kit/components";
import { standIn } from "./emoji.ts";

//
// Props.
//

interface EmojiGlyphProps {
  /** The emoji's text, in its tone. */
  readonly text: string;
  /** Its name, whose first letter the stand-in shows. */
  readonly name: string;
  readonly size: "small" | "large";
  readonly shouldDrawGlyphs: boolean;
}

//
// Style.
//

const Glyph = tiwi.text`
  text-center

  ${{
    size: {
      small: `
        text-[20px]
        leading-[24px]
      `,
      large: `
        text-[24px]
        leading-[29px]
      `,
    },
  }}
`;

const Stand = tiwi(Row)`
  items-center
  justify-center
  rounded-full
  bg-fill-3

  ${{
    size: {
      small: `
        w-5
        h-5
      `,
      large: `
        w-6
        h-6
      `,
    },
  }}
`;

const StandText = tiwi.text`
  text-xs
  font-medium
  text-secondary
`;

//
// Component.
//

export const EmojiGlyph: FC<EmojiGlyphProps> = props => {
  const { text, name, size, shouldDrawGlyphs } = props;

  if (shouldDrawGlyphs) {
    return <Glyph role="none" $size={size}>{text}</Glyph>;
  }
  return (
    <Stand role="none" $size={size}>
      <StandText>{standIn(name, text)}</StandText>
    </Stand>
  );
};
