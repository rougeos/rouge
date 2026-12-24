// Which image sizes the emoji font should carry (T131), at the interface's text sizes: a dev-only
// trial on its branch, not to land as it is. Lines of 13, 14 and 16 pt drawn off-screen by our
// renderer for a 2x display (drawn.canvas.tsx), from the font's 48 px images, from the same
// images shrunk by the sharper filter proposed for the renderer, from its 64 px ones, and from
// images made at the very size drawn. All are at the new size, 84% of the published one (emoji-build.py). They are pictures, not live text: live text would be
// drawn again from another image when the canvas is zoomed. The pictures are files outside the
// repository, in the folder KIT_DEV_EMOJI_PICTURES names.
import { existsSync } from "node:fs";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Column } from "@rouge-kit/components";
import { Tr } from "@rouge-kit/intl";
import { SizeRow } from "./sizeRow.tsx";

//
// Constants.
//

const FOLDER = process.env.KIT_DEV_EMOJI_PICTURES ?? "";

/** The text sizes, the side in pixels the renderer draws an emoji at for each at 2x, and what
 *  percentage that is of the 48 px and of the 64 px image. */
const SIZES = [
  { size: 13, side: 25, of48: 52, of64: 39 },
  { size: 14, side: 27, of48: 56, of64: 42 },
  { size: 16, side: 31, of48: 65, of64: 48 },
];

//
// Style.
//

const Layout = tiwi(Column)`
  w-[1440px]
  gap-6
`;

const Section = tiwi(Column)`
  gap-1
`;

const Heading = tiwi.text`
  text-base
  font-semibold
  text-primary
`;

const Note = tiwi.text`
  w-[1100px]
  text-xs
  text-secondary
  whitespace-normal
`;

//
// Entries.
//

export const Sizes = entry("Emoji: 48, 64 or exact-size images, at 13, 14 and 16 pt", () => (
  <Layout>
    {existsSync(`${FOLDER}/13-48-light.png`) ? (
      <>
        <Note><Tr>Each line was drawn by our renderer for a 2x display, then kept as a picture: at actual size in light and dark, and its first six emoji three times larger. View the canvas at 100% on a 2x display, where one pixel of a picture is one pixel of the screen. The exact-size images were made for this page from the 512 px originals, with the same sharper filter. Emoji are at the new size, 84% of the size this font is published at.</Tr></Note>
        {SIZES.map(({ size, side, of48, of64 }) => (
          <Section key={size}>
            <Heading><Tr>{size} pt text: an emoji is {side} pixels</Tr></Heading>
            <SizeRow folder={FOLDER} size={size} source="48" title={<Tr>From the 48 px image</Tr>} detail={<Tr>Scaled down to {of48}%</Tr>} />
            <SizeRow folder={FOLDER} size={size} source="lanczos" title={<Tr>48 px, sharper shrinking</Tr>} detail={<Tr>Proposed, our renderer does not do it yet</Tr>} />
            <SizeRow folder={FOLDER} size={size} source="64" title={<Tr>From the 64 px image</Tr>} detail={<Tr>Scaled down to {of64}%</Tr>} />
            <SizeRow folder={FOLDER} size={size} source="exact" title={<Tr>From an exact-size image</Tr>} detail={<Tr>{side} px, drawn 1:1</Tr>} />
          </Section>
        ))}
      </>
    ) : (
      <Note><Tr>No pictures to compare: name their folder in KIT_DEV_EMOJI_PICTURES, or in build/preview.env for the preview window.</Tr></Note>
    )}
  </Layout>
), { group: "Prototypes/Emoji", size: "content" });
