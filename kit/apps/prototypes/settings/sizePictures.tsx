// How large things are on a screen: a picture for each size, side by side over the row's whole
// width, from larger text to more space (T372). Each is the top left corner of a window with a few
// words in it, seen from far: the words and the window's buttons are as large as that size makes
// them, and the picture's edge cuts the window off (owner, 2026-12-30: "the scale picker looks too
// much like the theme picker. Let's have a zoomed out top left corner of a window maybe, with some
// text visible inside?"). No desktop and no wallpaper, so that it is not read as a theme. A screen
// turned on its side has upright pictures. No number anywhere (D208); the one that fits the
// screen's density says Default.
import { useRef, type FC } from "react";
import type { HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column, Pressable, Row } from "@rouge-kit/components";
import { strings } from "./strings.ts";
import { useRowWidth } from "./useRowWidth.ts";
import type { ScreenInfo } from "./useScreens.ts";

//
// Constants.
//

const GAP = 6, RING = 4, MOST = 5;

// The window's words at the default size, in points of the picture.
const TEXT = 11;

const LIGHT = { window: "#FFFFFF", line: "#00000024", title: "#000000E0", body: "#000000B0" } as const;
const DARK = { window: "#1C1C1E", line: "#FFFFFF2E", title: "#FFFFFFEB", body: "#FFFFFFB8" } as const;
// Our window's three controls: the accent, each a step lower in brightness (windowControl.tsx).
const CONTROL_SHADES = ["#00000000", "#0000002E", "#00000057"] as const;

//
// Props.
//

interface SizePicturesProps {
  readonly screen: ScreenInfo;
  /** Undefined: as the window that shows the pictures is. */
  readonly isDark: boolean | undefined;
  readonly testID: string;
  readonly onStep: (step: number) => void;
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
  gap-1.5
`;

const Choice = tiwi(Pressable)`
  flex
  flex-col
  min-w-0
  items-center
  gap-1
`;

const Frame = tiwi.view`
  p-0.5
  rounded-[10px]
  corner-continuous
  border-2
  border-transparent

  ${{
    chosen: "border-accent",
  }}
`;

const Picture = tiwi.view`
  relative
  overflow-hidden
  rounded-lg
  corner-continuous
  bg-fill-2
`;

const Window = tiwi.view`
  absolute
`;

const Control = tiwi.view`
  absolute
  rounded-full
  bg-accent
`;

const Shade = tiwi.view`
  absolute
  inset-0
  rounded-full
`;

const Line = tiwi.view`
  absolute
  h-px
`;

const Words = tiwi.text`
  absolute
`;

const Name = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary

  ${{
    chosen: "text-primary",
  }}
`;

//
// Component.
//

const fill = (tone: keyof typeof LIGHT, isDark: boolean | undefined) => (isDark == null ? { fill: LIGHT[tone], dark: { fill: DARK[tone] } } : { fill: (isDark ? DARK : LIGHT)[tone] });
const ink = (tone: keyof typeof LIGHT, isDark: boolean | undefined) => (isDark == null ? { color: LIGHT[tone], dark: { color: DARK[tone] } } : { color: (isDark ? DARK : LIGHT)[tone] });

export const SizePictures: FC<SizePicturesProps> = props => {
  const { screen, isDark, testID, onStep } = props;
  const room = useRef<HostNode>(null);
  const width = useRowWidth(room) + 2 * RING;
  const { sizes, defaultStep, step, rotation } = screen;
  // A screen with fewer sizes has pictures as large as one with five, from the start of the row.
  const w = Math.floor((width - (MOST - 1) * GAP) / MOST) - 2 * RING;
  const isTurned = rotation % 180 !== 0;
  // A window's corner, not the screen: tall enough for a few lines, and upright where the screen is.
  const h = Math.round(w * (isTurned ? 1.45 : 0.9));
  const last = sizes.length - 1;
  const nameOf = (i: number) => (i === defaultStep ? strings.sizeDefault : i === 0 ? strings.largerText : i === last ? strings.moreSpace : " ");

  return (
    <Room ref={room} role="none">
      <Layout role="radiogroup" aria-label={strings.displaySize} testID={testID}>
        {sizes.map((size, i) => {
          // Softened from the screen's own ratio, so that the smallest words can still be read.
          const k = (sizes[defaultStep]!.w / size.w) ** 0.7;
          const x = 8, y = 8;
          // Wider than the picture, so that no line wraps: the picture's edge cuts what is too long.
          const wide = 3 * w;
          return (
            <Choice key={size.w} label={i === defaultStep ? strings.sizeDefault : strings.sizeStep(i + 1, sizes.length)} testID={`${testID}-${i}`} onPress={() => onStep(i)}>
              <Frame role="none" $chosen={i === step}>
                <Picture role="none" style={{ w, h }}>
                  <Window role="none" style={{ abs: [x, y], w, h, radius: 7 * k, ...fill("window", isDark), bw: 0.5, bc: "#80808070", shadow: [[0, 2, 8, 0, "#00000033"]] }} />
                  {CONTROL_SHADES.map((shade, n) => (
                    <Control key={shade} role="none" style={{ abs: [x + (7 + n * 9) * k, y + 6 * k], w: 6 * k, h: 6 * k }}>
                      <Shade role="none" style={{ fill: shade }} />
                    </Control>
                  ))}
                  <Words role="none" style={{ abs: [x + 7 * k, y + 17 * k], w: wide, size: TEXT * k * 1.15, lh: TEXT * k * 1.5, weight: 700, ...ink("title", isDark) }}>{strings.sampleTitle}</Words>
                  <Line role="none" style={{ abs: [x + 7 * k, y + 17 * k + TEXT * k * 1.65], w, ...fill("line", isDark) }} />
                  {strings.sampleLines.map((text, n) => (
                    <Words key={text} role="none" style={{ abs: [x + 7 * k, y + 20 * k + TEXT * k * (1.65 + n * 1.35)], w: wide, size: TEXT * k, lh: TEXT * k * 1.35, ...ink("body", isDark) }}>{text}</Words>
                  ))}
                </Picture>
              </Frame>
              <Name $chosen={i === step}>{nameOf(i)}</Name>
            </Choice>
          );
        })}
      </Layout>
    </Room>
  );
};
