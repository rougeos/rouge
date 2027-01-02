// A small picture of the desktop (T372): the wallpaper, the menu bar, one or two windows and the
// dock, in light or dark, with the accent where a window has it. Hidden from assistive technology.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { FadingWallpaper } from "./fadingWallpaper.tsx";
import { WindowPicture } from "./windowPicture.tsx";

//
// Constants.
//

const TONES = {
  light: { strong: "#000000A6", bar: "#FFFFFFB8", dock: "#FFFFFF80" },
  dark: { strong: "#FFFFFFC4", bar: "#1C1C1EB8", dock: "#1C1C1E80" },
} as const;
const DOCK_APPS = ["#509CFE", "#81E281", "#FEB75E", "#FF92C9", "#828FFE", "#B9C0C8"] as const;

//
// Props.
//

export interface DesktopPictureProps {
  /** What is behind everything: its picture, or none for the gradient. Undefined: not known, and
   *  nothing is drawn as if it were. */
  readonly desktop: { readonly picture: string | undefined } | undefined;
  readonly w: number;
  readonly h: number;
  /** How large the interface is drawn: at 1 a window is about 128 by 78 points. */
  readonly unit: number;
  /** Undefined: as the window that shows the picture is. */
  readonly isDark: boolean | undefined;
  readonly accent: string;
  readonly hasSecondWindow?: boolean;
}

//
// Style.
//

const Frame = tiwi.view`
  absolute
  overflow-hidden
`;

const Unknown = tiwi.view`
  absolute
  inset-0
  bg-fill-3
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

export const DesktopPicture: FC<DesktopPictureProps> = props => {
  const { desktop, w, h, unit: u, isDark, accent, hasSecondWindow } = props;
  const dockW = (DOCK_APPS.length * 8 + 4) * u;
  const tone = (name: keyof typeof TONES.light) => (isDark === undefined
    ? { fill: TONES.light[name], dark: { fill: TONES.dark[name] } }
    : { fill: TONES[isDark ? "dark" : "light"][name] });

  return (
    <Frame role="none" style={{ abs: [0, 0], w, h }}>
      {desktop ? <FadingWallpaper picture={desktop.picture} w={w} h={h} /> : <Unknown role="none" />}
      {hasSecondWindow ? <WindowPicture x={112 * u} y={36 * u} w={104 * u} h={70 * u} unit={u} isDark={isDark} accent={accent} /> : null}
      <WindowPicture x={16 * u} y={17 * u} w={128 * u} h={74 * u} unit={u} isDark={isDark} accent={accent} />
      <Shape role="none" style={{ abs: [0, 0], w, h: 8 * u, ...tone("bar") }} />
      {[0, 1, 2].map(i => <Round key={i} role="none" style={{ abs: [(6 + i * 13) * u, 3.2 * u], w: (i === 0 ? 8 : 9) * u, h: 1.8 * u, ...tone("strong") }} />)}
      <Round role="none" style={{ abs: [w - 18 * u, 3.2 * u], w: 12 * u, h: 1.8 * u, ...tone("strong") }} />
      <Shape role="none" style={{ abs: [(w - dockW) / 2, h - 13 * u], w: dockW, h: 10 * u, radius: 3.5 * u, ...tone("dock"), bw: 0.5, bc: "#80808059" }} />
      {DOCK_APPS.map((color, i) => <Shape key={color} role="none" style={{ abs: [(w - dockW) / 2 + (3 + i * 8) * u, h - 11 * u], w: 6 * u, h: 6 * u, radius: 1.6 * u, fill: color }} />)}
    </Frame>
  );
};
