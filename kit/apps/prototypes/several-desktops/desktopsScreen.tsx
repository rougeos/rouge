// A drawn screen with several desktops beside each other (T629): the bar and the dock stay, the row
// of desktops moves under them.
import { memo, type FC, type ReactNode } from "react";
import { Pressable, Row, WindowFrame } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import type { SwipeEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { DESKTOPS, type DrawnDesktop } from "./desktops.ts";
import { DrawnContent } from "./drawnContent.tsx";

//
// Constants.
//

const SCREEN = { width: 900, height: 563 };

const CLOCK = "Wed 23 Dec 9:41";

const DOCK = ["bg-sky-500", "bg-emerald-500", "bg-amber-500", "bg-violet-500", "bg-rose-500"] as const;

//
// Props.
//

/** `moves`: each desktop has its own copy, which goes with it. `stays`: one, under them all. */
export type WallpaperWay = "moves" | "stays";

interface DesktopsScreenProps {
  readonly wallpaper: WallpaperWay;
  /** Between two desktops, in points. */
  readonly gap: number;
  readonly hasDots: boolean;
  /** Where the row is drawn, in desktops from the first. */
  readonly position: number;
  readonly chosen: number;
  readonly testID: string;
  readonly onSwipe?: (e: SwipeEvent) => void;
  readonly onGo?: (desktop: number) => void;
}

interface DesktopProps {
  /** None: an empty one, past the last that has windows. */
  readonly desktop: DrawnDesktop | undefined;
  readonly hasWallpaper: boolean;
  readonly isChosen: boolean;
}

//
// Style.
//

const Screen = tiwi.view`
  relative
  shrink-0
  overflow-hidden
  rounded-xl
  corner-continuous
  bg-black
`;

const Wallpaper = tiwi.view`
  absolute
  inset-0
  bg-linear-to-br
  from-[#3d6a8c]
  via-[#6b6a9b]
  to-[#c08a62]
`;

const Slot = tiwi.view`
  absolute
  inset-0
`;

const Place = tiwi.view`
  absolute
`;

const Bar = tiwi(Row)`
  absolute
  items-center
  top-0
  left-0
  right-0
  h-7
  px-4
  gap-4
  bg-material
  backdrop-material
  border-b-hairline
  border-line-1
`;

const BarText = tiwi.text`
  text-sm
  text-primary

  ${{
    bold: "font-semibold",
  }}
`;

const Spacer = tiwi.view`
  grow
`;

const DotPress = tiwi(Pressable)`
  flex
  items-center
  justify-center
  w-3
  h-6
`;

const Dot = tiwi.view`
  size-1.5
  rounded-full
  bg-inverse/30
  motion-state

  ${{
    on: "bg-inverse",
  }}
`;

const DockRow = tiwi(Row)`
  absolute
  left-0
  right-0
  bottom-2
  justify-center
`;

const Dock = tiwi(Row)`
  gap-1.5
  p-1.5
  rounded-2xl
  corner-continuous
  bg-material
  backdrop-material
  border-hairline
  border-line-1
`;

const Tile = tiwi.view`
  size-9
  rounded-lg
  corner-continuous
`;

//
// Component.
//

// Drawn once: the row moves it without drawing it again.
const Desktop: FC<DesktopProps> = memo(props => {
  const { desktop, hasWallpaper, isChosen } = props;
  return (
    <>
      {hasWallpaper ? <Wallpaper role="none" /> : undefined}
      {desktop?.windows.map((w, i) => (
        <Place key={w.title} role="none" style={{ abs: [w.x, w.y] }}>
          <WindowFrame title={w.title} width={w.width} height={w.height} isActive={isChosen && i === desktop.windows.length - 1}>
            <DrawnContent kind={w.kind} tint={desktop.tint} />
          </WindowFrame>
        </Place>
      ))}
    </>
  );
});

export const DesktopsScreen: FC<DesktopsScreenProps> = props => {
  const { wallpaper, gap, hasDots, position, chosen, testID, onSwipe, onGo } = props;
  // The empty one past the last is there once it is in sight, and goes when it is left.
  const count = Math.max(DESKTOPS.length, chosen + 1);
  const step = SCREEN.width + gap;
  const isInSight = (i: number) => Math.abs(i - position) * step < SCREEN.width;
  const slots: ReactNode[] = [];
  for (let i = 0; i <= DESKTOPS.length; i++) {
    if (isInSight(i)) {
      slots.push(
        <Slot key={i} role="group" aria-label={DESKTOPS[i]?.app ?? t`Empty desktop`} style={{ off: [(i - position) * step, 0] }} testID={`${testID}-desktop-${i}`}>
          <Desktop desktop={DESKTOPS[i]} hasWallpaper={wallpaper === "moves"} isChosen={i === chosen} />
        </Slot>,
      );
    }
  }

  return (
    <Screen style={{ w: SCREEN.width, h: SCREEN.height }} swipe={onSwipe ? "both" : undefined} onSwipe={onSwipe} testID={testID}>
      {wallpaper === "stays" ? <Wallpaper role="none" /> : undefined}
      {slots}
      <Bar>
        <BarText $bold testID={`${testID}-app`}>{DESKTOPS[chosen]?.app ?? "Files"}</BarText>
        <BarText><Tr>File</Tr></BarText>
        <BarText><Tr>Edit</Tr></BarText>
        <BarText><Tr>View</Tr></BarText>
        <Spacer />
        {hasDots && count > 1 ? (
          <Row testID={`${testID}-dots`}>
            {Array.from({ length: count }, (_, i) => i + 1).map(place => (
              <DotPress key={place} label={t`Desktop ${place}`} onPress={() => onGo?.(place - 1)} testID={`${testID}-dot-${place - 1}`}>
                <Dot role="none" $on={place - 1 === chosen} />
              </DotPress>
            ))}
          </Row>
        ) : undefined}
        <BarText>{CLOCK}</BarText>
      </Bar>
      <DockRow role="none">
        <Dock role="none">
          {DOCK.map(color => <Tile key={color} role="none" className={color} />)}
        </Dock>
      </DockRow>
    </Screen>
  );
};
