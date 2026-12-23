// One emoji drawn outside the grid (T616): at the panel's foot and among its tones. With the font,
// or, for a picture that must hold no maker's emoji artwork, a stand-in: the first letter of its
// name in a circle (and its tone's number), as the grid draws it.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Row } from "@rouge-kit/components";
import { standIn, type Drawing } from "./emoji.ts";

//
// Props.
//

interface EmojiGlyphProps {
  /** The emoji's text, in its tone. */
  readonly text: string;
  /** Its name, whose first letter the stand-in shows. */
  readonly name: string;
  readonly drawing: Drawing;
}

//
// Style.
//

// The grid's size and its solid color (emojiGrid.tsx): every emoji of the picker is drawn alike.
const Glyph = tiwi.text`
  text-center
  text-[28px]
  leading-[34px]
  text-primary-solid

  ${{
    drawing: {
      system: ``,
      trial: `
        font-mono
        ps-[2px]
        text-[23.5px]
      `,
    },
  }}
`;

const Stand = tiwi(Row)`
  items-center
  justify-center
  w-7
  h-7
  rounded-full
  bg-fill-3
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
  const { text, name, drawing } = props;

  if (drawing === "standIn") {
    return (
      <Stand role="none">
        <StandText>{standIn(name, text)}</StandText>
      </Stand>
    );
  }
  return <Glyph role="none" $drawing={drawing}>{text}</Glyph>;
};
