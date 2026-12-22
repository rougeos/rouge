// What a system change says (T194), white on the black of whatever holds it: the overlay's pill
// grown out of the bar (BarOverlay), or the now-playing panel's lower row while the panel is out.
// One family for the six changes: the icon first, always in the same place, then in the place of
// the level either the level (volume, the screen's brightness, the keyboard's light) or a few words
// (the microphone, caps lock: a state; the output: the device's name). The volume's icon follows the
// level (the speaker's waves); muted, the level is kept, faint, so the step it returns to shows.
// Words too long for their place fade out at their end, as the now-playing title does. It is a
// status, named with the whole change ("Volume, 56%"), its parts hidden from assistive technology.
//
// The icons are filled (the owner, 2026-12-22: "Let's try using filled icons for the
// speaker/brightness/keyboard/mic/screen."): the icon set's filled twin where it has one (the
// speaker with two waves, the sun, the microphone); for the others, until the set has their twins,
// a stand-in drawn here in layers by the twins' rules (kit/design/icons/lucide-filled): the shape's
// inside filled under its outline, so the outline's edge is the filled shape's edge, lines outside
// a shape kept as strokes, details inside a shape drawn as cuts in the black of what holds them.
// Caps lock on is the filled arrow, off the outlined one, so the two read apart.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { t, Tr, type Text } from "@rouge-kit/intl";
import type { FilledIcon, Icon as IconData } from "@rouge-kit/icons";
import { arrowBigUp, arrowBigUpDash, headphones, keyboard, laptop, mic, micOff, monitor, speaker, sun, volume1, volume2, volumeX } from "@rouge-kit/icons";
import { Icon, Row } from "@rouge-kit/components";
import { BAR_STEPS, type OutputDevice, type SystemChange } from "./bar-center.ts";

//
// Constants.
//

/** A filled icon: the set's twin, or a stand-in in layers: the inside of the shape (`fill`), the
 *  outline over it, the details cut out of it (`cuts`, drawn in black) and a line drawn over a
 *  cut (`over`). Paths on the icon set's 24 unit grid, from the outlines' own geometry. */
interface Filled {
  readonly twin?: FilledIcon;
  readonly fill?: string;
  readonly outline?: IconData;
  readonly cuts?: string;
  readonly over?: string;
}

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
  mic: { twin: mic },
  // The slash crosses the filled microphone with a gap on each side, as a cut.
  micOff: { twin: mic, cuts: "M2 2l20 20", over: "M2 2l20 20" },
  capsOn: {
    fill: "M14 16a1 1 0 0 0 1 -1v-2a1 1 0 0 1 1 -1h3.293a0.707 0.707 0 0 0 0.5 -1.207l-6.939 -6.939a1.207 1.207 0 0 0 -1.708 0l-6.94 6.94a0.707 0.707 0 0 0 0.5 1.206H8a1 1 0 0 1 1 1v2a1 1 0 0 0 1 1z",
    outline: arrowBigUpDash,
  },
  capsOff: { outline: arrowBigUp },
  // The hinge is a cut that stops short of the edges, so the laptop stays one shape.
  laptop: {
    fill: "M18 5a2 2 0 0 1 2 2v8.526a2 2 0 0 0 0.212 0.897l1.068 2.127a1 1 0 0 1 -0.9 1.45H3.62a1 1 0 0 1 -0.9 -1.45l1.068 -2.127A2 2 0 0 0 4 15.526V7a2 2 0 0 1 2 -2z",
    outline: laptop,
    cuts: "M18 15.987H6",
  },
  headphones: {
    fill: "M3 14h3a2 2 0 0 1 2 2v3a2 2 0 0 1 -2 2H5a2 2 0 0 1 -2 -2Z M21 14h-3a2 2 0 0 0 -2 2v3a2 2 0 0 0 2 2h1a2 2 0 0 0 2 -2Z",
    outline: headphones,
  },
  speaker: {
    fill: "M6 2h12a2 2 0 0 1 2 2v16a2 2 0 0 1 -2 2h-12a2 2 0 0 1 -2 -2v-16a2 2 0 0 1 2 -2Z",
    outline: speaker,
    cuts: "M12 6h0.01 M8 14a4 4 0 1 0 8 0a4 4 0 1 0 -8 0 M12 14h0.01",
  },
  monitor: {
    fill: "M4 3h16a2 2 0 0 1 2 2v10a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2v-10a2 2 0 0 1 2 -2Z",
    outline: monitor,
  },
} satisfies Record<string, Filled>;

/** The icon of each kind of output. */
const DEVICE_GLYPHS: Record<OutputDevice["kind"], Filled> = { speakers: GLYPHS.laptop, headphones: GLYPHS.headphones, speaker: GLYPHS.speaker, display: GLYPHS.monitor };

/** A cut's width, and the slash's gap, on the 24 unit grid (the twins' GAP; the slash's line and
 *  a gap of 1 on each side). */
const CUT = 2;
const SLASH_CUT = 1.75 + 2 * 1;

/** The icon's size, and what the level's or the words' place leaves of the width, in each place:
 *  in the pill 14 before the icon, 18 of it, 12 between and 18 at the end (T344's: a level of 170
 *  in 232); in the panel's lower row, the position's 16 at each side, the icon and 8 between. */
const SIZES = {
  pill: { icon: 18, around: 14 + 18 + 12 + 18 },
  panel: { icon: 14, around: 16 + 14 + 8 + 16 },
} as const;

//
// Props.
//

interface OverlayContentProps {
  readonly change: SystemChange;
  /** Where it is drawn: the overlay's pill, or the panel's lower row. */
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
const Glyph = tiwi.view`
  relative
  shrink-0
  text-white
`;

const GlyphLayer = tiwi.view`
  absolute
  top-0
  start-0
`;

// A detail cut out of a filled shape: drawn in the black of the pill or the panel under it.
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
// last 16 pt (the now-playing title's stand-in for a fade on truncated text).
const Fade = tiwi.scroll`
  shrink
  min-w-0
  scroll-fade-e-4
  scroll-fade-min-0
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
  const level = "level" in change ? Math.min(1, Math.max(0, change.level)) : undefined;
  const percent = level === undefined ? 0 : Math.round(level * 100);
  const isMuted = change.kind === "volume" && change.isMuted;
  const trackW = width - size.around;
  let glyph: Filled;
  let announcement: Text;
  let words: ReactNode = undefined;
  switch (change.kind) {
    case "volume": {
      const steps = Math.round(change.level * BAR_STEPS);
      glyph = isMuted || steps === 0 ? GLYPHS.volumeX : steps <= 6 ? GLYPHS.volume1 : GLYPHS.volume2;
      announcement = isMuted ? t`Volume, muted` : t`Volume, ${percent}%`;
      break;
    }
    case "brightness":
      glyph = GLYPHS.sun;
      announcement = t`Brightness, ${percent}%`;
      break;
    case "keyboard":
      glyph = GLYPHS.keyboard;
      announcement = t`Keyboard light, ${percent}%`;
      break;
    case "microphone":
      glyph = change.isMuted ? GLYPHS.micOff : GLYPHS.mic;
      announcement = change.isMuted ? t`Microphone off` : t`Microphone on`;
      words = change.isMuted ? <Tr>Microphone Off</Tr> : <Tr>Microphone On</Tr>;
      break;
    case "capsLock":
      glyph = change.isOn ? GLYPHS.capsOn : GLYPHS.capsOff;
      announcement = change.isOn ? t`Caps Lock on` : t`Caps Lock off`;
      words = change.isOn ? <Tr>Caps Lock On</Tr> : <Tr>Caps Lock Off</Tr>;
      break;
    case "output": {
      // The device's name is the system's, shown as it is.
      const device = change.device.name;
      glyph = DEVICE_GLYPHS[change.device.kind];
      announcement = t`Sound output: ${device}`;
      words = device;
      break;
    }
  }

  return (
    <Content $place={place} role="status" aria-label={announcement} focusable={false} testID={testID} style={{ w: width, h: height }}>
      <Glyph role="none" style={{ w: size.icon, h: size.icon }}>
        {glyph.twin ? <GlyphLayer role="none"><Icon icon={glyph.twin} isFilled size={size.icon} /></GlyphLayer> : null}
        {glyph.fill ? <GlyphLayer role="none"><Icon icon={{ name: "fill", o: "", f: glyph.fill }} isFilled size={size.icon} /></GlyphLayer> : null}
        {glyph.outline ? <GlyphLayer role="none"><Icon icon={glyph.outline} size={size.icon} stroke={1.75} /></GlyphLayer> : null}
        {glyph.cuts ? <GlyphLayer role="none"><Cut icon={{ name: "cuts", o: glyph.cuts }} size={size.icon} stroke={glyph.over ? SLASH_CUT : CUT} /></GlyphLayer> : null}
        {glyph.over ? <GlyphLayer role="none"><Icon icon={{ name: "over", o: glyph.over }} size={size.icon} stroke={1.75} /></GlyphLayer> : null}
      </Glyph>
      {level === undefined ? (
        <Fade horizontal role="none" style={{ max_w: trackW }}>
          <Words $place={place}>{words}</Words>
        </Fade>
      ) : (
        <Track role="none" style={{ w: trackW }}>
          <Fill role="none" $look={isMuted ? "muted" : "on"} style={{ w: level * trackW }} />
        </Track>
      )}
    </Content>
  );
};
