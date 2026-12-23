// What a system change says in the overlay's pill (T555), white on its black: the Desktop
// prototype's OverlayContent (T194) for what this step shows, Caps Lock. The icon first, then in
// the place of a level a few words; words too long for their place (a long translation) fade out
// at their end. It is a status, named with the whole change ("Caps Lock on"), its parts hidden
// from assistive technology.
//
// The icons are filled (the owner, 2026-12-22: "Let's try using filled icons for the
// speaker/brightness/keyboard/mic/screen."). Caps Lock on is the arrow with its dash, filled: until
// the icon set has its twin, a stand-in in two layers, the inside under the set's outline, so that
// the outline's edge is the filled shape's (kit/design/icons/lucide-filled). Off is the outlined
// arrow, so that the two read apart.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t, Tr } from "@rouge-kit/intl";
import { arrowBigUp, arrowBigUpDash } from "@rouge-kit/icons";
import { Icon, Row } from "@rouge-kit/components";
import type { SystemChange } from "./overlay.ts";

//
// Constants.
//

/** The inside of the arrow with its dash, on the icon set's 24 unit grid, from its outline. */
const CAPS_ON_FILL = "M14 16a1 1 0 0 0 1 -1v-2a1 1 0 0 1 1 -1h3.293a0.707 0.707 0 0 0 0.5 -1.207l-6.939 -6.939a1.207 1.207 0 0 0 -1.708 0l-6.94 6.94a0.707 0.707 0 0 0 0.5 1.206H8a1 1 0 0 1 1 1v2a1 1 0 0 0 1 1z";

/** The icon's size, and what the words' place leaves of the width: 14 before the icon, 18 of it,
 *  12 between and 18 at the end (T344's: a level of 170 in the pill's 232). */
const ICON = 18;
const AROUND = 14 + 18 + 12 + 18;

//
// Props.
//

interface OverlayContentProps {
  readonly change: SystemChange;
  /** Its size, in points: the pill's at rest. */
  readonly width: number;
  readonly height: number;
  readonly testID: string;
}

//
// Style.
//

const Content = tiwi(Row)`
  items-center
  gap-3
  ps-3.5
  pe-4.5
  text-white
`;

// The icon's box, its layers one over the other.
const Glyph = tiwi.view`
  relative
  shrink-0
  w-[18px]
  h-[18px]
  text-white
`;

const GlyphLayer = tiwi.view`
  absolute
  top-0
  start-0
`;

// The words' place: as wide as the words, up to the level's; longer words fade out over their
// last 16 pt.
const Fade = tiwi.scroll`
  shrink
  min-w-0
  scroll-fade-e-4
  scroll-fade-min-0
`;

const Words = tiwi.text`
  shrink-0
  font-medium
  text-[13px]
  leading-4
  text-white/90
`;

//
// Component.
//

export const OverlayContent: FC<OverlayContentProps> = props => {
  const { change, width, height, testID } = props;
  const { isOn } = change;

  return (
    <Content role="status" aria-label={isOn ? t`Caps Lock on` : t`Caps Lock off`} focusable={false} testID={testID} style={{ w: width, h: height }}>
      <Glyph role="none">
        {isOn ? (
          <GlyphLayer role="none">
            <Icon icon={{ name: "caps-on-fill", o: "", f: CAPS_ON_FILL }} isFilled size={ICON} />
          </GlyphLayer>
        ) : null}
        <GlyphLayer role="none">
          <Icon icon={isOn ? arrowBigUpDash : arrowBigUp} size={ICON} stroke={1.75} />
        </GlyphLayer>
      </Glyph>
      <Fade horizontal role="none" style={{ max_w: width - AROUND }}>
        <Words>{isOn ? <Tr>Caps Lock On</Tr> : <Tr>Caps Lock Off</Tr>}</Words>
      </Fade>
    </Content>
  );
};
