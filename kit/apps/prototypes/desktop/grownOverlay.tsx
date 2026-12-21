// The system change overlay (volume, brightness) grown out of the black bar with the now-playing
// motion instead of a liquid pill (T344; the owner, 2026-12-21: "Let's also have an agent try a
// version of the system overlays using this same animation instead of the liquid pills."). The
// same motion as the now-playing panel (NowPlayingGrowth): a black pill starts inside the bar, or
// inside the notch, and grows to its place under it on the grow's spring, its content (the icon and
// the level, white) inside it and clipped by it, fading in with a blur; it goes back the other way,
// the content fading first. Its start is its caller's: from a smaller box its content grows with
// it, as the panel's does (the owner: "Maybe something that's 50% of the size?"); started from a
// circle around the icon ("as if it was growing from just the icon"), the content keeps its size,
// the icon at the circle's middle, and moves to its place as the pill widens. A change to another kind
// while it is out (volume to brightness) cross-fades its content with the library's CrossFade ("when
// going from volume to brightness while the pill is open, let's use the standard crossblurfade
// control"); a new level of the same kind updates in place. The pill's size and its place are the
// liquid pill's (T226), so the two can be compared.
//
// As T194's overlay, it is a status named with the whole change, never takes the focus or a press,
// and nothing in it changes on hover.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import type { Icon as IconData } from "@rouge-kit/icons";
import { CrossFade, Icon, Row } from "@rouge-kit/components";
import { NowPlayingGrowth, type NowPlayingBox, type NowPlayingHold } from "./nowPlayingGrowth.tsx";
import type { NowPlayingGrow } from "./nowPlaying.ts";

//
// Constants.
//

/** The icon's size, and how far its middle is from the pill's start (its padding, then half). */
const ICON = 18;
const ICON_MIDDLE = 14 + ICON / 2;

//
// Props.
//

interface GrownOverlayProps {
  /** The change in words, for assistive technology ("Volume, 50%"): the status's name. */
  readonly announcement: string;
  /** What the change is about (volume, brightness): another cross-fades the content. */
  readonly contentKey: string;
  readonly icon: IconData;
  /** The value, from 0 to 1; undefined for a change without one. */
  readonly level: number | undefined;
  /** The level is kept but does not apply (the sound muted): drawn faint. */
  readonly isMuted: boolean;
  /** Shown: it comes out (or stays and updates in place); not shown: it goes back. */
  readonly isShown: boolean;
  /** Where it grows from, inside the bar or the notch, and where it rests. */
  readonly from: NowPlayingBox;
  readonly to: NowPlayingBox;
  /** Grown from its icon (a circle around it: the content keeps its size), or from `from` with
   *  its content growing with it. */
  readonly isFromIcon: boolean;
  readonly grow: NowPlayingGrow;
  /** A moment held still, for looking at: a share of the way out or of the way back. */
  readonly hold: NowPlayingHold | undefined;
  readonly testID: string;
}

//
// Style.
//

const Status = tiwi.view`
  flex
  items-center
`;

const Content = tiwi(Row)`
  items-center
  gap-3
  ps-3.5
  pe-4.5
  text-white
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

//
// Component.
//

export const GrownOverlay: FC<GrownOverlayProps> = props => {
  const { announcement, contentKey, icon, level, isMuted, isShown, from, to, isFromIcon, grow, hold, testID } = props;
  const share = level === undefined ? undefined : Math.min(1, Math.max(0, level));
  // The level's track fills the pill less the icon, the gap and the ends' padding.
  const trackW = to.w - 62;

  return (
    <NowPlayingGrowth
      from={from}
      to={to}
      grow={grow}
      corners="pill"
      startAnchor={isFromIcon ? ICON_MIDDLE : undefined}
      isShown={isShown}
      hold={hold}
      testID={`${testID}-shape`}
      onHoverChange={undefined}
    >
      <Status role="status" aria-label={announcement} focusable={false} testID={testID} style={{ w: to.w, h: to.h }}>
        <CrossFade contentKey={contentKey} testID={`${testID}-content`}>
          <Content role="none" style={{ w: to.w, h: to.h }}>
            <Icon icon={icon} size={ICON} stroke={1.75} />
            {share === undefined ? null : (
              <Track role="none" style={{ w: trackW }}>
                <Fill role="none" $look={isMuted ? "muted" : "on"} style={{ w: share * trackW }} />
              </Track>
            )}
          </Content>
        </CrossFade>
      </Status>
    </NowPlayingGrowth>
  );
};
