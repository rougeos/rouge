// What a system change says in the overlay's pill (T555), white on its black: the Desktop
// prototype's OverlayContent (T194) for what the bar shows, Caps Lock, the volume, the display's
// brightness and the keyboard's light. The icon first, always in the same place, then in the place
// of a level either the level (the volume, a light) or a few words (Caps Lock). The volume's icon follows the level (the speaker's waves); muted, the
// level is kept, faint, so the step it returns to shows; above full (amplified elsewhere), it is
// drawn full. Words too long for their place (a long translation) fade out at their end. It is a
// status, named with the whole change ("Volume, 56%"), its parts hidden from assistive
// technology.
//
// The icons are filled (the owner, 2026-12-22: "Let's try using filled icons for the
// speaker/brightness/keyboard/mic/screen."): the icon set's filled twin where it has one (the
// speaker with two waves, the sun); for the others, until the set has their twins, a stand-in in
// layers, the inside under the set's outline, so that the outline's edge is the filled shape's
// (kit/design/icons/lucide-filled), with the details inside a shape cut out of it in the pill's
// black. Caps Lock on is the arrow with its dash, filled; off is the
// outlined arrow, so that the two read apart.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t, Tr, type Text } from "@rouge-kit/intl";
import { arrowBigUp, arrowBigUpDash, keyboard, sun, volume1, volume2, volumeX, type FilledIcon, type Icon as IconData } from "@rouge-kit/icons";
import { Icon, Row } from "@rouge-kit/components";
import { OVERLAY_PILL, VOLUME_STEPS, type SystemChange } from "./overlay.ts";

//
// Types.
//

/** A filled icon: the set's twin, or a stand-in in layers, the inside of the shape (`fill`, on
 *  the icon set's 24 unit grid, from its outline's geometry) under the outline, and the details
 *  cut out of it (`cuts`). */
interface Glyph {
  readonly twin?: FilledIcon;
  readonly fill?: string;
  readonly outline?: IconData;
  readonly cuts?: string;
}

//
// Constants.
//

const SPEAKER_BODY = "M11 4.702a0.705 0.705 0 0 0 -1.203 -0.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0 -1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 0.997 0.413l3.383 3.384A0.705 0.705 0 0 0 11 19.298z";

const GLYPHS = {
  volumeX: { fill: SPEAKER_BODY, outline: volumeX },
  volume1: { fill: SPEAKER_BODY, outline: volume1 },
  volume2: { twin: volume2 },
  sun: { twin: sun },
  keyboard: {
    fill: "M4 4h16a2 2 0 0 1 2 2v12a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-12a2 2 0 0 1 2 -2Z",
    outline: keyboard,
    cuts: "M10 8h0.01 M12 12h0.01 M14 8h0.01 M16 12h0.01 M18 8h0.01 M6 8h0.01 M7 16h10 M8 12h0.01",
  },
  capsOn: {
    fill: "M14 16a1 1 0 0 0 1 -1v-2a1 1 0 0 1 1 -1h3.293a0.707 0.707 0 0 0 0.5 -1.207l-6.939 -6.939a1.207 1.207 0 0 0 -1.708 0l-6.94 6.94a0.707 0.707 0 0 0 0.5 1.206H8a1 1 0 0 1 1 1v2a1 1 0 0 0 1 1z",
    outline: arrowBigUpDash,
  },
  capsOff: { outline: arrowBigUp },
} satisfies Record<string, Glyph>;

/** The icon's size, and what is around the place of the level or the words: 14 before the icon, 18 of
 *  it, 12 between and 18 at the end (T344's: a level of 170 in 232). */
const ICON = 18;
const AROUND = 14 + ICON + 12 + 18;

/** A cut's width, on the 24 unit grid (the twins' gap). */
const CUT = 2;

/** The steps up to which the speaker shows one wave (the prototype's). */
const ONE_WAVE_STEPS = 6;

//
// Props.
//

interface OverlayContentProps {
  readonly change: SystemChange;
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
const GlyphBox = tiwi.view`
  relative
  shrink-0
  text-white
`;

const GlyphLayer = tiwi.view`
  absolute
  top-0
  start-0
`;

// A detail cut out of a filled shape: drawn in the black of the pill under it.
const Cut = tiwi(Icon)`
  text-black
`;

const Track = tiwi.view`
  h-1
  rounded-full
  bg-white/20
`;

const Fill = tiwi.view`
  h-1
  rounded-full

  ${{
    look: {
      on: `bg-white`,
      muted: `bg-white/35`,
    },
  }}
`;

// The words' place: as wide as the words, up to the level's; longer words fade out over their
// last 16 pt, the whole fade as soon as they are cut by a point (the fade's default grows over the
// last 96 pt still hidden, which made words a few points too long read as cut), and 16 pt however
// narrow the place (not its default 12% of the place).
const Fade = tiwi.scroll`
  shrink
  min-w-0
  scroll-fade-[100%]
  scroll-fade-e-4
  scroll-fade-min-0
  scroll-fade-reveal-e-[1px]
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
  const { change, testID } = props;
  const room = OVERLAY_PILL.w - AROUND;
  // Drawn from silent to full; amplified above full is drawn full.
  const level = change.kind === "capsLock" ? 0 : Math.min(1, Math.max(0, change.level));
  const percent = Math.round(level * 100);
  let glyph: Glyph;
  let label: Text;
  if (change.kind === "volume") {
    const steps = Math.round(level * VOLUME_STEPS);
    glyph = change.isMuted || steps === 0 ? GLYPHS.volumeX : steps <= ONE_WAVE_STEPS ? GLYPHS.volume1 : GLYPHS.volume2;
    label = change.isMuted ? t`Volume, muted` : t`Volume, ${percent}%`;
  } else if (change.kind === "brightness") {
    glyph = GLYPHS.sun;
    label = t`Brightness, ${percent}%`;
  } else if (change.kind === "keyboard") {
    glyph = GLYPHS.keyboard;
    label = t`Keyboard light, ${percent}%`;
  } else {
    glyph = change.isOn ? GLYPHS.capsOn : GLYPHS.capsOff;
    label = change.isOn ? t`Caps Lock on` : t`Caps Lock off`;
  }

  return (
    <Content role="status" aria-label={label} focusable={false} testID={testID} style={{ w: OVERLAY_PILL.w, h: OVERLAY_PILL.h }}>
      <GlyphBox role="none" style={{ w: ICON, h: ICON }}>
        {glyph.twin ? <GlyphLayer role="none"><Icon icon={glyph.twin} isFilled size={ICON} /></GlyphLayer> : null}
        {glyph.fill ? <GlyphLayer role="none"><Icon icon={{ name: "fill", o: "", f: glyph.fill }} isFilled size={ICON} /></GlyphLayer> : null}
        {glyph.outline ? <GlyphLayer role="none"><Icon icon={glyph.outline} size={ICON} stroke={1.75} /></GlyphLayer> : null}
        {glyph.cuts ? <GlyphLayer role="none"><Cut icon={{ name: "cuts", o: glyph.cuts }} size={ICON} stroke={CUT} /></GlyphLayer> : null}
      </GlyphBox>
      {change.kind !== "capsLock" ? (
        <Track role="none" style={{ w: room }}>
          <Fill role="none" $look={change.kind === "volume" && change.isMuted ? "muted" : "on"} style={{ w: level * room }} />
        </Track>
      ) : (
        <Fade horizontal role="none" style={{ max_w: room }}>
          <Words>{change.isOn ? <Tr>Caps Lock On</Tr> : <Tr>Caps Lock Off</Tr>}</Words>
        </Fade>
      )}
    </Content>
  );
};
