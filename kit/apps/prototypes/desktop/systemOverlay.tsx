// The overlay the desktop shows when a system value changes from the keyboard or a device: the
// sound's volume and mute, the screen's and the keyboard's brightness, the microphone's mute, a new
// output, caps lock, a disc ejected (T194). One design covers them all: an icon, an optional level
// and an optional short label. Three boxes are put to the owner (systemOverlay.canvas.tsx): a
// pill (shown under the menu bar or above the dock), the classic square, and a capsule in the menu
// bar. It is drawn above everything and never takes the focus or a press: it is a status, named
// with the whole change ("Volume, 50%"), its parts hidden from assistive technology. It appears and
// goes without motion, and nothing in it changes on hover.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { Icon as IconData } from "@rouge-kit/icons";
import { Column, Icon, Row } from "@rouge-kit/components";

//
// Types.
//

/** The box: a pill of 232 by 44, the classic square of 200, or a capsule 24 tall in the menu bar. */
export type SystemOverlayDesign = "pill" | "square" | "bar";

//
// Constants.
//

/** The square's level: one segment a step of the keys (16 steps, as the classic one). */
const STEPS = Array.from({ length: 16 }, (_, i) => i);

/** The level's track, in points (the pill's fills its body: 232 less 14, 18, 12 and 18). */
const TRACK_W: Record<Exclude<SystemOverlayDesign, "square">, number> = { pill: 170, bar: 88 };

/** The icon's size and stroke (grid units) in each box. */
const ICON: Record<SystemOverlayDesign, { readonly size: number; readonly stroke: number }> = {
  pill: { size: 18, stroke: 1.75 },
  square: { size: 96, stroke: 1.25 },
  bar: { size: 14, stroke: 1.75 },
};

//
// Props.
//

interface SystemOverlayProps {
  readonly design: SystemOverlayDesign;
  /** The change in words, for assistive technology ("Volume, 50%"): the status's name. */
  readonly announcement: string;
  readonly icon: IconData;
  /** The value, from 0 to 1; undefined for a change without one (caps lock). */
  readonly level: number | undefined;
  /** A short label (the new output's name), or undefined. */
  readonly label: string | undefined;
  /** The level is kept but does not apply (the sound muted): drawn faint. */
  readonly isMuted?: boolean;
  readonly testID?: string;
}

//
// Style.
//

const Surface = tiwi(Row)`
  items-center
  text-primary
  bg-frosted-2
  backdrop-blur-popup
  border-hairline
  border-line-1
  corner-continuous

  ${{
    design: {
      pill: `
        w-[232px]
        h-11
        gap-3
        ps-3.5
        pe-4.5
        rounded-full
        shadow-menu
      `,
      square: `
        flex-col
        justify-end
        size-[200px]
        gap-[22px]
        pb-[22px]
        rounded-4xl
        shadow-floating
      `,
      bar: `
        h-6
        gap-2
        ps-2
        pe-3
        rounded-full
        shadow-menu
      `,
    },
  }}
`;

const Body = tiwi(Column)`
  ${{
    design: {
      pill: `
        grow
        gap-1
      `,
      square: `
        items-center
        gap-3
      `,
      bar: `
        flex-row
        items-center
        gap-2
      `,
    },
  }}
`;

const Label = tiwi.text`
  text-primary
  whitespace-nowrap

  ${{
    design: {
      pill: `text-xs`,
      square: `text-sm`,
      bar: `text-xs`,
    },
  }}
`;

const Track = tiwi.view`
  h-1
  rounded-full
  bg-fill-4

  ${{
    design: {
      pill: `w-[170px]`,
      bar: `w-[88px]`,
    },
  }}
`;

const Fill = tiwi.view`
  h-1
  rounded-full

  ${{
    look: {
      on: `bg-inverse`,
      muted: `bg-line-3`,
    },
  }}
`;

const Steps = tiwi(Row)`
  gap-0.5
`;

const Step = tiwi.view`
  w-2
  h-1.5
  rounded-[1px]

  ${{
    look: {
      on: `bg-inverse`,
      muted: `bg-line-3`,
      off: `bg-fill-4`,
    },
  }}
`;

//
// Component.
//

export const SystemOverlay: FC<SystemOverlayProps> = props => {
  const { design, announcement, icon, level, label, isMuted, testID } = props;
  const share = level === undefined ? undefined : Math.min(1, Math.max(0, level));
  const look = isMuted ? "muted" : "on";

  return (
    <Surface role="status" aria-label={announcement} focusable={false} testID={testID} $design={design}>
      <Icon icon={icon} size={ICON[design].size} stroke={ICON[design].stroke} />
      <Body role="none" $design={design}>
        {label === undefined ? null : <Label role="none" $design={design}>{label}</Label>}
        {share === undefined ? null : design === "square" ? (
          <Steps role="none">
            {STEPS.map(i => <Step key={i} role="none" $look={i < Math.round(share * STEPS.length) ? look : "off"} />)}
          </Steps>
        ) : (
          <Track role="none" $design={design}>
            <Fill role="none" $look={look} style={{ w: share * TRACK_W[design] }} />
          </Track>
        )}
      </Body>
    </Surface>
  );
};
