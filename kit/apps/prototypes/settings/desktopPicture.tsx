// A small picture of the desktop (T372): the wallpaper, the menu bar, one or two windows and the dock,
// in light or dark, with the accent where a window has it. Light or Dark, the size of things and the
// screens' arrangement are all shown with it, so that each is a picture of what will be there.
//
// `unit` is how large the interface is drawn: at 1 a window is about 128 by 78 points. A screen with
// larger text is the same picture with a larger unit, and one with more space with a smaller one:
// the second window comes into view as there is room for it. Hidden from assistive technology.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { FadingWallpaper } from "./fadingWallpaper.tsx";

//
// Constants.
//

const LIGHT = { window: "#FFFFFF", side: "#EFEFF1", line: "#0000002E", strong: "#000000A6", bar: "#FFFFFFB8", dock: "#FFFFFF80" } as const;
const DARK = { window: "#1C1C1E", side: "#2B2B2E", line: "#FFFFFF38", strong: "#FFFFFFC4", bar: "#1C1C1EB8", dock: "#1C1C1E80" } as const;
// Our window's three controls: the accent, each a step lower in brightness (windowControl.tsx).
const CONTROL_SHADES = ["#00000000", "#0000002E", "#00000057"] as const;
const DOCK_APPS = ["#509CFE", "#81E281", "#FEB75E", "#FF92C9", "#828FFE", "#B9C0C8"] as const;

type Tone = keyof typeof LIGHT;

//
// Props.
//

interface DesktopPictureProps {
  readonly wallpaper: string;
  readonly w: number;
  readonly h: number;
  readonly unit: number;
  /** Undefined: as the window that shows the picture is. */
  readonly isDark: boolean | undefined;
  /** The accent, where a window shows it. */
  readonly accent: string;
  readonly hasSecondWindow?: boolean;
  /** Left out in the arrangement, where the wallpaper says which screen is which. */
  readonly hasWindows?: boolean;
  /** The dock: the main screen has it. The menu bar is on every screen. */
  readonly hasDock?: boolean;
}

interface WindowPictureProps {
  readonly x: number;
  readonly y: number;
  readonly w: number;
  readonly h: number;
  readonly unit: number;
  readonly isDark: boolean | undefined;
  readonly accent: string;
}

//
// Style.
//

const Frame = tiwi.view`
  absolute
  overflow-hidden
`;

const Shape = tiwi.view`
  absolute
`;

const Round = tiwi.view`
  absolute
  rounded-full
`;

//
// Component.
//

const fill = (tone: Tone, isDark: boolean | undefined) => (isDark == null ? { fill: LIGHT[tone], dark: { fill: DARK[tone] } } : { fill: (isDark ? DARK : LIGHT)[tone] });

const WindowPicture: FC<WindowPictureProps> = props => {
  const { x, y, w, h, unit: u, isDark, accent } = props;
  const side = w * 0.3;
  const line = Math.max(1, 2 * u);

  return (
    <Frame role="none" style={{ abs: [x, y], w, h, radius: 5 * u, ...fill("window", isDark), bw: 0.5, bc: "#80808059", shadow: [[0, 2 * u, 8 * u, 0, "#00000040"]] }}>
      <Shape role="none" style={{ abs: [0, 0], w: side, h, ...fill("side", isDark) }} />
      {CONTROL_SHADES.map((shade, i) => (
        <Round key={shade} role="none" style={{ abs: [(5 + i * 5) * u, 5 * u], w: 3 * u, h: 3 * u, fill: accent }}>
          <Round role="none" style={{ abs: [0, 0], w: 3 * u, h: 3 * u, fill: shade }} />
        </Round>
      ))}
      <Shape role="none" style={{ abs: [4 * u, 14 * u], w: side - 8 * u, h: 7 * u, radius: 2 * u, fill: accent }} />
      {[0, 1, 2, 3].map((i) => <Round key={i} role="none" style={{ abs: [7 * u, (25.5 + i * 7) * u], w: side * (i % 2 === 0 ? 0.55 : 0.42), h: line, ...fill("line", isDark) }} />)}
      <Round role="none" style={{ abs: [side + 8 * u, 11 * u], w: w * 0.3, h: line * 1.6, ...fill("strong", isDark) }} />
      {[0.55, 0.6, 0.48, 0.57].map((share, i) => <Round key={share} role="none" style={{ abs: [side + 8 * u, (21 + i * 7) * u], w: w * share, h: line, ...fill("line", isDark) }} />)}
      <Shape role="none" style={{ abs: [w - 28 * u, h - 14 * u], w: 21 * u, h: 8 * u, radius: 2.5 * u, fill: accent }} />
    </Frame>
  );
};

export const DesktopPicture: FC<DesktopPictureProps> = props => {
  const { wallpaper, w, h, unit: u, isDark, accent, hasSecondWindow, hasWindows = true, hasDock = true } = props;
  const dockW = (DOCK_APPS.length * 8 + 4) * u;

  return (
    <Frame role="none" style={{ abs: [0, 0], w, h }}>
      <FadingWallpaper id={wallpaper} w={w} h={h} />
      {hasWindows && hasSecondWindow ? <WindowPicture x={112 * u} y={36 * u} w={104 * u} h={70 * u} unit={u} isDark={isDark} accent={accent} /> : null}
      {hasWindows ? <WindowPicture x={16 * u} y={17 * u} w={128 * u} h={74 * u} unit={u} isDark={isDark} accent={accent} /> : null}
      <Shape role="none" style={{ abs: [0, 0], w, h: 8 * u, ...fill("bar", isDark) }} />
      {[0, 1, 2].map((i) => <Round key={i} role="none" style={{ abs: [(6 + i * 13) * u, 3.2 * u], w: (i === 0 ? 8 : 9) * u, h: 1.8 * u, ...fill("strong", isDark) }} />)}
      <Round role="none" style={{ abs: [w - 18 * u, 3.2 * u], w: 12 * u, h: 1.8 * u, ...fill("strong", isDark) }} />
      {hasDock ? (
        <>
          <Shape role="none" style={{ abs: [(w - dockW) / 2, h - 13 * u], w: dockW, h: 10 * u, radius: 3.5 * u, ...fill("dock", isDark), bw: 0.5, bc: "#80808059" }} />
          {DOCK_APPS.map((color, i) => <Shape key={color} role="none" style={{ abs: [(w - dockW) / 2 + (3 + i * 8) * u, h - 11 * u], w: 6 * u, h: 6 * u, radius: 1.6 * u, fill: color }} />)}
        </>
      ) : null}
    </Frame>
  );
};
