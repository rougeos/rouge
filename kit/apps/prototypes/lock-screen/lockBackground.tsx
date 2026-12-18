// What the lock screen is drawn over (T205): the user's own wallpaper (the desktop prototype's, or a
// bright picture to judge legibility over), or one of the two animated backgrounds. Under the
// clock and the names, every one gets the same veil: a gradient of black at 30% at the top and
// the bottom, clear in the middle, so that white text keeps its contrast over a bright wallpaper.
// Never exposed to assistive technology and never takes a press.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Poster } from "../materials/poster.tsx";
import { BandsBackground, type BackgroundDensity } from "./bandsBackground.tsx";
import { DunesBackground } from "./dunesBackground.tsx";

//
// Types.
//

export type LockBackgroundKind = "wallpaper" | "bright" | "bands" | "dunes";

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
  const { kind, w, h, color, speed, density, isFrozen } = props;

  return (
    <>
      {kind === "wallpaper" ? <Wallpaper role="none" testID="lock-background" style={{ abs: [0, 0], w, h }} /> : null}
      {kind === "bright" ? (
        <Bright role="none" testID="lock-background" style={{ abs: [0, 0], w, h }}>
          <Poster w={w} h={h} seed={8} label="" />
        </Bright>
      ) : null}
      {kind === "bands" ? <BandsBackground w={w} h={h} color={color} speed={speed} density={density} isFrozen={isFrozen} /> : null}
      {kind === "dunes" ? <DunesBackground w={w} h={h} color={color} speed={speed} density={density} isFrozen={isFrozen} /> : null}
      <Veil role="none" style={{ abs: [0, 0], w, h }} />
    </>
  );
};
