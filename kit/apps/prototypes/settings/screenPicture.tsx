// One screen as a small picture (T372): its dark edge, and in it the desktop as large or as small as the
// screen's size makes it. In the arrangement it is as large as it is in points beside the others.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { DesktopPicture } from "./desktopPicture.tsx";

//
// Constants.
//

// The small desktop's window is 128 units wide and about 900 points on a screen.
const POINTS_A_UNIT = 7;

//
// Props.
//

interface ScreenPictureProps {
  readonly w: number;
  readonly h: number;
  /** The screen's width in points, at the size shown. */
  readonly points: number;
  readonly wallpaper: string;
  readonly accent: string;
  readonly isDark: boolean | undefined;
  readonly hasWindows: boolean;
  readonly hasDock: boolean;
}

//
// Style.
//

const Layout = tiwi.view`
  flex
  flex-col
  items-center
  shrink-0
`;

const Edge = tiwi.view`
  relative
  overflow-hidden
  corner-continuous
  bg-[#0B0B0D]
  dark:bg-[#48484E]
`;

const Glass = tiwi.view`
  absolute
  overflow-hidden
  corner-continuous
`;

//
// Component.
//

export const ScreenPicture: FC<ScreenPictureProps> = props => {
  const { w, h, points, wallpaper, accent, isDark, hasWindows, hasDock } = props;
  const edge = Math.max(1.5, w * 0.012);
  const radius = Math.max(3, w * 0.03);
  const inner = w - 2 * edge;

  return (
    <Layout role="none">
      <Edge role="none" style={{ w, h, radius }}>
        <Glass role="none" style={{ abs: [edge, edge], w: inner, h: h - 2 * edge, radius: radius - edge }}>
          <DesktopPicture wallpaper={wallpaper} w={inner} h={h - 2 * edge} unit={(inner / points) * POINTS_A_UNIT} isDark={isDark} accent={accent} hasSecondWindow hasWindows={hasWindows} hasDock={hasDock} />
        </Glass>
      </Edge>
    </Layout>
  );
};
