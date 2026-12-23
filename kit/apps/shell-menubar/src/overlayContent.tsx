// What a system change says in the overlay's pill (T555), white on its black: the Desktop
// prototype's OverlayContent (T194) for what the bar shows, Caps Lock and the volume. The icon
// first, always in the same place, then in the place of a level either the level (the volume) or a
// few words (Caps Lock). The volume's icon follows the level (the speaker's waves); muted, the
// level is kept, faint, so the step it returns to shows; above full (amplified elsewhere), it is
// drawn full. Words too long for their place (a long translation) fade out at their end. It is a
// status, named with the whole change ("Volume, 56%"), its parts hidden from assistive
// technology.
//
// The icons are filled (the owner, 2026-12-22: "Let's try using filled icons for the
// speaker/brightness/keyboard/mic/screen."): the icon set's filled twin where it has one (the
// speaker with two waves); for the others, until the set has their twins, a stand-in in two
// layers, the inside under the set's outline, so that the outline's edge is the filled shape's
// (kit/design/icons/lucide-filled). Caps Lock on is the arrow with its dash, filled; off is the
// outlined arrow, so that the two read apart.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t, Tr, type Text } from "@rouge-kit/intl";
import { arrowBigUp, arrowBigUpDash, volume1, volume2, volumeX, type FilledIcon, type Icon as IconData } from "@rouge-kit/icons";
import { Icon, Row } from "@rouge-kit/components";
import { VOLUME_STEPS, type SystemChange } from "./overlay.ts";

//
// Types.
//

/** A filled icon: the set's twin, or a stand-in in layers, the inside of the shape (`fill`, on
 *  the icon set's 24 unit grid, from its outline's geometry) under the outline. */
interface Glyph {
  readonly twin?: FilledIcon;
  readonly fill?: string;
  readonly outline?: IconData;
}

//
// Constants.
//

const SPEAKER_BODY = "M11 4.702a0.705 0.705 0 0 0 -1.203 -0.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0 -1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 0.997 0.413l3.383 3.384A0.705 0.705 0 0 0 11 19.298z";

const GLYPHS = {
  volumeX: { fill: SPEAKER_BODY, outline: volumeX },
  volume1: { fill: SPEAKER_BODY, outline: volume1 },
  volume2: { twin: volume2 },
  capsOn: {
    fill: "M14 16a1 1 0 0 0 1 -1v-2a1 1 0 0 1 1 -1h3.293a0.707 0.707 0 0 0 0.5 -1.207l-6.939 -6.939a1.207 1.207 0 0 0 -1.708 0l-6.94 6.94a0.707 0.707 0 0 0 0.5 1.206H8a1 1 0 0 1 1 1v2a1 1 0 0 0 1 1z",
    outline: arrowBigUpDash,
  },
  capsOff: { outline: arrowBigUp },
} satisfies Record<string, Glyph>;

/** The icon's size, and what the level's or the words' place leaves of the width, in each place:
 *  in the pill 14 before the icon, 18 of it, 12 between and 18 at the end (T344's: a level of 170
 *  in 232); in the now-playing panel's lower row, the position's 16 at each side, the icon and 8
 *  between (the prototype's). */
const SIZES = {
  pill: { icon: 18, around: 14 + 18 + 12 + 18 },
  panel: { icon: 14, around: 16 + 14 + 8 + 16 },
} as const;

/** The steps up to which the speaker shows one wave (the prototype's). */
const ONE_WAVE_STEPS = 6;

//
// Props.
//

interface OverlayContentProps {
  readonly change: SystemChange;
  /** Where it is drawn: the overlay's pill, or the now-playing panel's lower row. */
  readonly place: "pill" | "panel";
  /** Its size, in points: the pill's or the row's, at rest. */
  readonly width: number;
  readonly height: number;
  readonly testID: string;
}

//
// Style.
//

const Content = tiwi(Row)`
  items-center
  text-white

  ${{
    place: {
      pill: `
        gap-3
        ps-3.5
        pe-4.5
      `,
      panel: `
        gap-2
        px-4
      `,
    },
  }}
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
  text-white/90

  ${{
    place: {
      pill: `
        text-[13px]
        leading-4
      `,
      panel: `
        text-[11px]
        leading-[12px]
      `,
    },
  }}
`;

//
// Component.
//

export const OverlayContent: FC<OverlayContentProps> = props => {
  const { change, place, width, height, testID } = props;
  const size = SIZES[place];
  const room = width - size.around;
  // Drawn from silent to full; amplified above full is drawn full.
  const level = change.kind === "volume" ? Math.min(1, Math.max(0, change.level)) : 0;
  let glyph: Glyph;
  let label: Text;
  if (change.kind === "volume") {
    const percent = Math.round(level * 100);
    const steps = Math.round(level * VOLUME_STEPS);
    glyph = change.isMuted || steps === 0 ? GLYPHS.volumeX : steps <= ONE_WAVE_STEPS ? GLYPHS.volume1 : GLYPHS.volume2;
    label = change.isMuted ? t`Volume, muted` : t`Volume, ${percent}%`;
  } else {
    glyph = change.isOn ? GLYPHS.capsOn : GLYPHS.capsOff;
    label = change.isOn ? t`Caps Lock on` : t`Caps Lock off`;
  }

  return (
    <Content $place={place} role="status" aria-label={label} focusable={false} testID={testID} style={{ w: width, h: height }}>
      <GlyphBox role="none" style={{ w: size.icon, h: size.icon }}>
        {glyph.twin ? <GlyphLayer role="none"><Icon icon={glyph.twin} isFilled size={size.icon} /></GlyphLayer> : null}
        {glyph.fill ? <GlyphLayer role="none"><Icon icon={{ name: "fill", o: "", f: glyph.fill }} isFilled size={size.icon} /></GlyphLayer> : null}
        {glyph.outline ? <GlyphLayer role="none"><Icon icon={glyph.outline} size={size.icon} stroke={1.75} /></GlyphLayer> : null}
      </GlyphBox>
      {change.kind === "volume" ? (
        <Track role="none" style={{ w: room }}>
          <Fill role="none" $look={change.isMuted ? "muted" : "on"} style={{ w: level * room }} />
        </Track>
      ) : (
        <Fade horizontal role="none" style={{ max_w: room }}>
          <Words $place={place}>{change.isOn ? <Tr>Caps Lock On</Tr> : <Tr>Caps Lock Off</Tr>}</Words>
        </Fade>
      )}
    </Content>
  );
};
