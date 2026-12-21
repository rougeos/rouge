// What the lock screen is drawn over (T205): the user's own wallpaper (the desktop prototype's, or a
// bright picture to judge legibility over), one of the two animated backgrounds drawn by the
// renderer's shapes, or the dust (T223) or the gold (T232), drawn by our own GPU code. A wallpaper is
// blurred (radius 40, once: it does not move) and dimmed by black at 25%, as GNOME and KDE treat
// theirs, so that white text reads over any picture; the animated backgrounds are dark by design.
// Under the clock and the names every one then gets the same veil: a gradient of black at 30% at
// the top and the bottom, clear in the middle.
// Never exposed to assistive technology and never takes a press.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Poster } from "../materials/poster.tsx";
import { BandsBackground, type BackgroundDensity } from "./bandsBackground.tsx";
import { DunesBackground } from "./dunesBackground.tsx";
import { DustBackground } from "./dustBackground.tsx";
import { GoldBackground, type GoldLight } from "./goldBackground.tsx";

//
// Types.
//

export type LockBackgroundKind = "wallpaper" | "bright" | "bands" | "dunes" | "dust" | "gold";

//
// Props.
//

interface LockBackgroundProps {
  readonly kind: LockBackgroundKind;
  readonly w: number;
  readonly h: number;
  readonly color: string;
  readonly speed: number;
  readonly density: BackgroundDensity;
  readonly isFrozen?: boolean;
  /** With `isFrozen`, the moment the dust or the gold shows, in seconds of its own time. */
  readonly time?: number;
  /** The light bands without their glows (bandsBackground.tsx). */
  readonly isLean?: boolean;
  /** The dust's depth of field and brightness (dustBackground.tsx). */
  readonly focus?: number;
  readonly brightness?: number;
  /** The gold's light, what it passes through, and the flakes' shine (goldBackground.tsx). */
  readonly rays?: number;
  readonly light?: GoldLight;
  readonly shine?: number;
  /** The gold: the clock's id, to be drawn around it, and the sign-in move (goldBackground.tsx). */
  readonly shapeOf?: string;
  readonly isEntering?: boolean;
  readonly enterLength?: number;
  readonly travel?: number;
  /** The move backward (locking, T310). */
  readonly isReversed?: boolean;
  /** How much a flake streaks as the camera passes it (T310). */
  readonly streak?: number;
  readonly enterAt?: number;
  /** The gold: how long a change of color takes, in seconds (T310). */
  readonly colorLength?: number;
}

//
// Style.
//

// The desktop prototype's wallpaper (desktop.tsx), the same three colors.
const Wallpaper = tiwi.view`
  absolute
  bg-linear-to-br
  from-[#3d4a5c]
  via-[#5b4a6b]
  to-[#8a6a52]
`;

const Bright = tiwi.view`
  absolute
`;

const Dim = tiwi.view`
  absolute
  bg-black/25
`;

const Veil = tiwi.view`
  absolute
  bg-linear-to-b
  from-black/30
  via-transparent
  to-black/30
`;

//
// Component.
//

export const LockBackground: FC<LockBackgroundProps> = props => {
  const { kind, w, h, color, speed, density, isFrozen, time, isLean, focus, brightness, rays, light, shine, shapeOf, isEntering, enterLength, travel, enterAt, isReversed, streak, colorLength } = props;

  return (
    <>
      {kind === "wallpaper" ? <Wallpaper role="none" testID="lock-background" style={{ abs: [0, 0], w, h }} /> : null}
      {kind === "bright" ? (
        <Bright role="none" testID="lock-background" style={{ abs: [0, 0], w, h, blur: 40 }}>
          <Poster w={w} h={h} seed={8} label="" />
        </Bright>
      ) : null}
      {kind === "bands" ? <BandsBackground w={w} h={h} color={color} speed={speed} density={density} isFrozen={isFrozen} isLean={isLean} /> : null}
      {kind === "dunes" ? <DunesBackground w={w} h={h} color={color} speed={speed} density={density} isFrozen={isFrozen} /> : null}
      {kind === "dust" ? <DustBackground w={w} h={h} color={color} speed={speed} density={density} isFrozen={isFrozen} time={time} focus={focus} brightness={brightness} /> : null}
      {kind === "gold" ? <GoldBackground w={w} h={h} color={color} speed={speed} density={density} isFrozen={isFrozen} time={time} focus={focus} brightness={brightness} rays={rays} light={light} shine={shine} shapeOf={shapeOf} layer={shapeOf ? "behind" : undefined} isEntering={isEntering} enterLength={enterLength} travel={travel} enterAt={enterAt} isReversed={isReversed} streak={streak} colorLength={colorLength} /> : null}
      {kind === "wallpaper" || kind === "bright" ? <Dim role="none" style={{ abs: [0, 0], w, h }} /> : null}
      <Veil role="none" style={{ abs: [0, 0], w, h }} />
    </>
  );
};
