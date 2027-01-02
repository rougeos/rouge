// The desktop's picture and the lock screen's, side by side at the top of the Wallpaper page (T372).
// While the lock screen follows the desktop they only show; with a picture of its own, one of the two
// is chosen, and the collections under them set that one. The lock screen's is sharp or blurred.
import { useRef, type FC } from "react";
import { useIsMotionReduced, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column, Pressable, Row } from "@rouge-kit/components";
import { DesktopPicture } from "./desktopPicture.tsx";
import { strings } from "./strings.ts";
import { useRowWidth } from "./useRowWidth.ts";
import { FadingWallpaper } from "./fadingWallpaper.tsx";

//
// Constants.
//

const GAP = 12;
const RING = 4;

export type WallpaperPlace = "desktop" | "lock";

//
// Props.
//

interface WallpaperPreviewsProps {
  readonly desktop: string;
  readonly lock: string;
  readonly isLockBlurred: boolean;
  /** The one the collections set; none while both have one picture. */
  readonly place: WallpaperPlace | undefined;
  readonly isDark: boolean | undefined;
  readonly accent: string;
  readonly testID: string;
  readonly onChoosePlace: (place: WallpaperPlace) => void;
}

//
// Style.
//

// What is measured: the row as it is given, whatever the pictures in it are.
const Room = tiwi(Column)`
  w-full
  min-w-0
`;

// The pictures start and end where the row's text does: the room for their rings is outside.
const Layout = tiwi(Row)`
  -mx-1
  gap-3
  pt-3
  pb-2.5
`;

const Choice = tiwi(Pressable)`
  flex
  flex-col
  flex-1
  min-w-0
  items-center
  gap-1.5
`;

const Frame = tiwi.view`
  p-0.5
  rounded-[13px]
  corner-continuous
  border-2
  border-transparent

  ${{
    chosen: "border-accent",
  }}
`;

const Picture = tiwi.view`
  relative
  rounded-[10px]
  corner-continuous
  overflow-hidden
`;

const Layer = tiwi.view`
  absolute
`;

// The blurred picture, over the sharp one: it comes and goes on the library's motion for a change in
// place, and a switch turned back half way turns it round from where it is.
const Blurred = tiwi.view`
  absolute
  opacity-0

  ${{
    shown: "opacity-100",
    moves: "motion-state",
  }}
`;

const Clock = tiwi.view`
  absolute
  flex
  flex-col
  items-center
`;

const Time = tiwi.text`
  font-semibold
  text-white
`;

const Day = tiwi.text`
  font-medium
  text-white
`;

const Name = tiwi.text`
  text-xs
  text-primary
`;

//
// Component.
//

export const WallpaperPreviews: FC<WallpaperPreviewsProps> = props => {
  const { desktop, lock, isLockBlurred, place, isDark, accent, testID, onChoosePlace } = props;
  const room = useRef<HostNode>(null);
  const width = useRowWidth(room) + 2 * RING;
  const w = Math.floor((width - GAP) / 2) - 2 * RING;
  const h = Math.round(w * 0.6);
  const isMotionReduced = useIsMotionReduced();
  // Blurred, the picture is drawn past the screen on every side, so that its edges do not darken.
  const blur = w * 0.03;
  const over = 3 * blur;
  const disc = w * 0.075;

  const pictures = [
    { id: "desktop", name: strings.desktop, picture: <DesktopPicture wallpaper={desktop} w={w} h={h} unit={w / 260} isDark={isDark} accent={accent} hasSecondWindow /> },
    { id: "lock", name: strings.lockScreen, picture: (
      <>
        <Layer role="none" style={{ abs: [0, 0], w, h }}>
          <FadingWallpaper id={lock} w={w} h={h} />
        </Layer>
        <Blurred role="none" $shown={isLockBlurred} $moves={!isMotionReduced} style={{ abs: [-over, -over], w: w + 2 * over, h: h + 2 * over, blur }} testID={`${testID}-blurred`}>
          <FadingWallpaper id={lock} w={w + 2 * over} h={h + 2 * over} />
        </Blurred>
        <Clock role="none" style={{ abs: [0, h * 0.13], w }}>
          <Day role="none" style={{ size: w * 0.034, lh: w * 0.045 }}>Monday, December 28</Day>
          <Time role="none" style={{ size: w * 0.13, lh: w * 0.15 }}>10:24</Time>
        </Clock>
        <Layer role="none" style={{ abs: [(w - disc) / 2, h * 0.76], w: disc, h: disc, radius: disc / 2, fill: "#FFFFFFD9" }} />
      </>
    ) },
  ] as const;

  return (
    <Room ref={room} role="none">
      <Layout role={place != null ? "radiogroup" : "none"} aria-label={place != null ? strings.chooseFor : undefined} testID={testID}>
        {pictures.map(({ id, name, picture }) => (
          <Choice key={id} label={name} isDisabled={place == null} testID={`${testID}-${id}`} onPress={() => onChoosePlace(id)}>
            <Frame role="none" $chosen={place === id}>
              <Picture role="none" style={{ w, h }}>{picture}</Picture>
            </Frame>
            <Name>{name}</Name>
          </Choice>
        ))}
      </Layout>
    </Room>
  );
};
