// What the content looks like as it scrolls under a page's header (T545), behind the header's
// controls. One of four, chosen on the entry's panel:
//   - Blur: the card's own color, at the look's tint, over one backdrop blur, ending on the header's
//     edge (the Messages header's).
//   - Soft: the same at the top, then a blur that weakens in bands of 2 pt, eased to nothing, while
//     the color runs out, 12 pt under the header: no edge to see.
//   - Fade: nothing here. The page's own scroll fade makes the content run out (navigationWindow.tsx).
//   - Solid: the card's color.
// At rest, with nothing beneath, all four are the card's color.
//
// A backdrop blur takes in what is drawn past its element's own box, so along the card's edges the
// window's gray would smudge into the header. The card's color lies over the blur there and runs
// out inward: over 24 pt at the sides, where a page's panels start, and over 12 pt at the top.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "@rouge-kit/components";
import type { HeaderLook } from "./headerLook.ts";

//
// Constants.
//

/** How far under the header the soft edge ends, and the bands its blur weakens in, in points. */
const SOFT_REACH = 12;
const SOFT_BAND = 2;
const SOFT_BANDS = 14;

//
// Props.
//

interface HeaderMaterialProps {
  readonly look: HeaderLook;
  readonly testID: string;
}

//
// Style.
//

// From the card's top, across it; its bands one under the other.
const Layer = tiwi(Column)`
  absolute
  top-0
  inset-x-0
`;

const Blur = tiwi.view`
  w-full
  shrink-0
`;

const Tint = tiwi.view`
  w-full
  shrink-0

  ${{
    edge: {
      hard: `bg-window-content`,
      soft: `
        bg-linear-to-b
        from-window-content
        to-window-content/0
      `,
    },
  }}
`;

const EdgeCover = tiwi.view`
  absolute

  ${{
    edge: {
      start: `
        inset-y-0
        left-0
        w-6
        bg-linear-to-r
        from-window-content
        to-window-content/0
      `,
      end: `
        inset-y-0
        right-0
        w-6
        bg-linear-to-l
        from-window-content
        to-window-content/0
      `,
      top: `
        top-0
        inset-x-0
        h-3
        bg-linear-to-b
        from-window-content
        to-window-content/0
      `,
    },
  }}
`;

//
// Component.
//

export const HeaderMaterial: FC<HeaderMaterialProps> = props => {
  const { look, testID } = props;
  const { material, height, blur, tint } = look;

  if (material === "fade") {
    return null;
  }
  const isSoft = material === "soft";
  const isSolid = material === "solid";
  const weakening = isSoft ? SOFT_BANDS * SOFT_BAND : 0;
  const full = isSoft ? height + SOFT_REACH - weakening : height;

  return (
    <Layer role="none" testID={testID}>
      <Blur role="none" style={{ h: full, bblur: isSolid ? 0 : blur }} />
      {isSoft ? Array.from({ length: SOFT_BANDS }, (_, i) => (
        <Blur key={i} role="none" style={{ h: SOFT_BAND, bblur: blur * (1 - (i + 1) / (SOFT_BANDS + 1)) ** 2 }} />
      )) : null}
      <Layer role="none" style={{ opacity: isSolid ? 1 : tint }}>
        <Tint role="none" $edge="hard" style={{ h: full }} />
        {isSoft ? <Tint role="none" $edge="soft" style={{ h: weakening }} /> : null}
      </Layer>
      <EdgeCover role="none" $edge="start" />
      <EdgeCover role="none" $edge="end" />
      <EdgeCover role="none" $edge="top" />
    </Layer>
  );
};
