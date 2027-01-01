// What the lock screen is drawn over (T205): the user's own wallpaper (the desktop prototype's, or a
// bright picture to judge legibility over), one of the two animated backgrounds drawn by the
// renderer's shapes, or the dust (T223) or the gold (T232), drawn by our own GPU code. A wallpaper is
// blurred (radius 40, once: it does not move) and dimmed by black at 25%, as GNOME and KDE treat
// theirs, so that white text reads over any picture; the animated backgrounds are dark by design.
// Under the clock and the names every one then gets the same veil: a gradient of black at 30% at
// the top and the bottom, clear in the middle (the gold draws it itself).
// Never exposed to assistive technology and never takes a press.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { CrossFade } from "@rouge-kit/components";
import { GoldBackground, type BackgroundDensity, type GoldLight, type LightMotion } from "@rouge-kit/lock-look";
import { Poster } from "../materials/poster.tsx";
import { BandsBackground } from "./bandsBackground.tsx";
import { DunesBackground } from "./dunesBackground.tsx";
import { DustBackground } from "./dustBackground.tsx";
import { PersonWallpaper } from "./personWallpaper.tsx";
import type { LockUser } from "./users.ts";

//
// Types.
//

export type LockBackgroundKind = "wallpaper" | "bright" | "bands" | "dunes" | "dust" | "gold" | "own" | "ownBlurred";

/** The chosen person's own wallpaper, sharp or blurred (T310): what the desktop behind shows too. */
export const isOwnWallpaper = (kind: LockBackgroundKind) => kind === "own" || kind === "ownBlurred";

//
// Props.
//

interface LockBackgroundProps {
  readonly kind: LockBackgroundKind;
  /** The chosen person: their own wallpaper, for "own" and "ownBlurred". */
  readonly person?: LockUser;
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
  /** How the gold's shafts move, and how fast (goldBackground.tsx; T3116). */
  readonly motion?: LightMotion;
  readonly motionSpeed?: number;
  /** The gold: the clock's id, to be drawn around it, and the sign-in move (goldBackground.tsx). */
  readonly shapeOf?: string;
  readonly isEntering?: boolean;
  readonly enterLength?: number;
  readonly travel?: number;
  /** The move backward (locking, T310). */
  readonly isReversed?: boolean;
  /** The screen's corner radius in points, for the gold (T310). */
  readonly cornerRadius?: number;
  /** The move's curve, a CSS cubic Bézier (T310). */
  readonly curve?: readonly [number, number, number, number];
  /** How much a flake streaks as the camera passes it (T310). */
  readonly streak?: number;
  /** The gold: over how deep a band a flake near the lens fades as the camera passes it (T310). */
  readonly lensFade?: number;
  readonly enterAt?: number;
  /** The gold: how long a change of color takes, in seconds (T310). */
  readonly colorLength?: number;
  /** How long one background takes to cross into another, in milliseconds (T310). */
  readonly fadeLength?: 300 | 600;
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

const Backdrop = tiwi.view`
  absolute
`;

const Fill = tiwi.view`
  overflow-hidden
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
  const { kind, person, w, h, color, speed, density, isFrozen, time, isLean, focus, brightness, rays, light, shine, motion, motionSpeed, shapeOf, isEntering, enterLength, travel, enterAt, isReversed, curve, streak, lensFade, colorLength, cornerRadius, fadeLength = 600 } = props;
  // What is drawn: a person's own wallpaper is one each; the others are one for everybody, and take
  // another person's color in place (the gold eases to it).
  const drawn = isOwnWallpaper(kind) && person ? `${kind}-${person.id}` : kind;

  // Another person chosen whose background is another: the two cross with a blur fade (T310).
  return (
    <Backdrop role="none" style={{ abs: [0, 0], w, h }}>
      <CrossFade contentKey={drawn} duration={fadeLength} blurFade={12} resize="instant" testID="lock-backdrop">
        <Fill role="none" style={{ w, h }}>
          {kind === "wallpaper" ? <Wallpaper role="none" testID="lock-background" style={{ abs: [0, 0], w, h }} /> : null}
          {kind === "bright" ? (
            <Bright role="none" testID="lock-background" style={{ abs: [0, 0], w, h, blur: 40 }}>
              <Poster w={w} h={h} seed={8} label="" />
            </Bright>
          ) : null}
          {kind === "bands" ? <BandsBackground w={w} h={h} color={color} speed={speed} density={density} isFrozen={isFrozen} isLean={isLean} /> : null}
          {kind === "dunes" ? <DunesBackground w={w} h={h} color={color} speed={speed} density={density} isFrozen={isFrozen} /> : null}
          {kind === "dust" ? <DustBackground w={w} h={h} color={color} speed={speed} density={density} isFrozen={isFrozen} time={time} focus={focus} brightness={brightness} /> : null}
          {kind === "gold" ? <GoldBackground w={w} h={h} color={color} speed={speed} density={density} isFrozen={isFrozen} time={time} focus={focus} brightness={brightness} rays={rays} light={light} shine={shine} motion={motion} motionSpeed={motionSpeed} shapeOf={shapeOf} layer={shapeOf ? "behind" : undefined} isEntering={isEntering} enterLength={enterLength} travel={travel} enterAt={enterAt} isReversed={isReversed} curve={curve} streak={streak} lensFade={lensFade} cornerRadius={cornerRadius} veil={0.3} colorLength={colorLength} /> : null}
          {isOwnWallpaper(kind) && person ? <PersonWallpaper user={person} w={w} h={h} isBlurred={kind === "ownBlurred"} /> : null}
          {kind === "wallpaper" || kind === "bright" || isOwnWallpaper(kind) ? <Dim role="none" style={{ abs: [0, 0], w, h }} /> : null}
          {/* The gold draws its own, the same: a gradient over a whole moving screen is slow (T310). */}
          {kind === "gold" ? null : <Veil role="none" style={{ abs: [0, 0], w, h }} />}
        </Fill>
      </CrossFade>
    </Backdrop>
  );
};
