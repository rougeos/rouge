// A window in a small picture of the desktop (desktopPicture.tsx), in light or dark, with the accent.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const TONES = {
  light: { window: "#FFFFFF", side: "#EFEFF1", line: "#0000002E", strong: "#000000A6" },
  dark: { window: "#1C1C1E", side: "#2B2B2E", line: "#FFFFFF38", strong: "#FFFFFFC4" },
} as const;
// Our window's three controls: the accent, each a step lower in brightness (windowControl.tsx).
const CONTROL_SHADES = ["#00000000", "#0000002E", "#00000057"] as const;

//
// Props.
//

export interface WindowPictureProps {
  readonly x: number;
  readonly y: number;
  readonly w: number;
  readonly h: number;
  /** How large the interface is drawn: at 1 a window is about 128 by 78 points. */
  readonly unit: number;
  /** Undefined: as the window that shows the picture is. */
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

export const WindowPicture: FC<WindowPictureProps> = props => {
  const { x, y, w, h, unit: u, isDark, accent } = props;
  const side = w * 0.3;
  const line = Math.max(1, 2 * u);
  const tone = (name: keyof typeof TONES.light) => (isDark === undefined
    ? { fill: TONES.light[name], dark: { fill: TONES.dark[name] } }
    : { fill: TONES[isDark ? "dark" : "light"][name] });

  return (
    <Frame role="none" style={{ abs: [x, y], w, h, radius: 5 * u, ...tone("window"), bw: 0.5, bc: "#80808059", shadow: [[0, 2 * u, 8 * u, 0, "#00000040"]] }}>
      <Shape role="none" style={{ abs: [0, 0], w: side, h, ...tone("side") }} />
      {CONTROL_SHADES.map((shade, i) => (
        <Round key={shade} role="none" style={{ abs: [(5 + i * 5) * u, 5 * u], w: 3 * u, h: 3 * u, fill: accent }}>
          <Round role="none" style={{ abs: [0, 0], w: 3 * u, h: 3 * u, fill: shade }} />
        </Round>
      ))}
      <Shape role="none" style={{ abs: [4 * u, 14 * u], w: side - 8 * u, h: 7 * u, radius: 2 * u, fill: accent }} />
      {[0, 1, 2, 3].map(i => <Round key={i} role="none" style={{ abs: [7 * u, (25.5 + i * 7) * u], w: side * (i % 2 === 0 ? 0.55 : 0.42), h: line, ...tone("line") }} />)}
      <Round role="none" style={{ abs: [side + 8 * u, 11 * u], w: w * 0.3, h: line * 1.6, ...tone("strong") }} />
      {[0.55, 0.6, 0.48, 0.57].map((share, i) => <Round key={share} role="none" style={{ abs: [side + 8 * u, (21 + i * 7) * u], w: w * share, h: line, ...tone("line") }} />)}
      <Shape role="none" style={{ abs: [w - 28 * u, h - 14 * u], w: 21 * u, h: 8 * u, radius: 2.5 * u, fill: accent }} />
    </Frame>
  );
};
