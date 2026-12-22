// What a system change says (T194), white on the black of whatever holds it: the overlay's pill
// grown out of the bar (BarOverlay), or the now-playing panel's lower row while the panel is out.
// One family for the six changes: the icon first, always in the same place, then in the place of
// the level either the level (volume, the screen's brightness, the keyboard's light) or a few words
// (the microphone, caps lock: a state; the output: the device's name). The volume's icon follows the
// level (the speaker's waves); muted, the level is kept, faint, so the step it returns to shows.
// Words too long for their place fade out at their end, as the now-playing title does. It is a
// status, named with the whole change ("Volume, 56%"), its parts hidden from assistive technology.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { t, Tr, type Text } from "@rouge-kit/intl";
import type { Icon as IconData } from "@rouge-kit/icons";
import { arrowBigUp, arrowBigUpDash, headphones, keyboard, laptop, mic, micOff, monitor, speaker, sun, volume1, volume2, volumeX } from "@rouge-kit/icons";
import { Icon, Row } from "@rouge-kit/components";
import { BAR_STEPS, type OutputDevice, type SystemChange } from "./bar-center.ts";

//
// Constants.
//

/** The icon of each kind of output. */
const DEVICE_ICONS: Record<OutputDevice["kind"], IconData> = { speakers: laptop, headphones, speaker, display: monitor };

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

// The icon's ink: caps lock off is drawn dim, so that on and off read apart at a glance (the two
// arrows differ only by the bar under one).
const Glyph = tiwi.view`
  flex

  ${{
    look: {
      on: `text-white`,
      dim: `text-white/45`,
    },
  }}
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
  let icon: IconData;
  let announcement: Text;
  let words: ReactNode = undefined;
  switch (change.kind) {
    case "volume": {
      const steps = Math.round(change.level * BAR_STEPS);
      icon = isMuted || steps === 0 ? volumeX : steps <= 6 ? volume1 : volume2;
      announcement = isMuted ? t`Volume, muted` : t`Volume, ${percent}%`;
      break;
    }
    case "brightness":
      icon = sun;
      announcement = t`Brightness, ${percent}%`;
      break;
    case "keyboard":
      icon = keyboard;
      announcement = t`Keyboard light, ${percent}%`;
      break;
    case "microphone":
      icon = change.isMuted ? micOff : mic;
      announcement = change.isMuted ? t`Microphone off` : t`Microphone on`;
      words = change.isMuted ? <Tr>Microphone Off</Tr> : <Tr>Microphone On</Tr>;
      break;
    case "capsLock":
      icon = change.isOn ? arrowBigUpDash : arrowBigUp;
      announcement = change.isOn ? t`Caps Lock on` : t`Caps Lock off`;
      words = change.isOn ? <Tr>Caps Lock On</Tr> : <Tr>Caps Lock Off</Tr>;
      break;
    case "output": {
      // The device's name is the system's, shown as it is.
      const device = change.device.name;
      icon = DEVICE_ICONS[change.device.kind];
      announcement = t`Sound output: ${device}`;
      words = device;
      break;
    }
  }

  return (
    <Content $place={place} role="status" aria-label={announcement} focusable={false} testID={testID} style={{ w: width, h: height }}>
      <Glyph role="none" $look={change.kind === "capsLock" && !change.isOn ? "dim" : "on"}>
        <Icon icon={icon} size={size.icon} stroke={1.75} />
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
