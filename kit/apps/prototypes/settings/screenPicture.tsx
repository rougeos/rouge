// One screen as a small picture (T372): its dark edge, and in it the desktop as large or as small as the
// screen's size makes it. In the arrangement it is as large as it is in points beside the others; alone
// it can have its stand, or a laptop's base.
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
  readonly hasBars: boolean;
  readonly foot?: "laptop" | "monitor";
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

const Neck = tiwi.view`
  bg-[#8E8E94]
  dark:bg-[#6A6A70]
`;

const Base = tiwi.view`
  rounded-full
  bg-[#B4B4BA]
  dark:bg-[#7C7C84]
`;

//
// Component.
//

export const ScreenPicture: FC<ScreenPictureProps> = props => {
  const { w, h, points, wallpaper, accent, isDark, hasBars, foot } = props;
  const edge = Math.max(1.5, w * 0.012);
  const radius = Math.max(3, w * 0.03);
  const inner = w - 2 * edge;

  return (
    <Layout role="none">
      <Edge role="none" style={{ w, h, radius }}>
        <Glass role="none" style={{ abs: [edge, edge], w: inner, h: h - 2 * edge, radius: radius - edge }}>
          <DesktopPicture wallpaper={wallpaper} w={inner} h={h - 2 * edge} unit={(inner / points) * POINTS_A_UNIT} isDark={isDark} accent={accent} hasSecondWindow hasBars={hasBars} />
        </Glass>
      </Edge>
      {foot === "monitor" ? <Neck role="none" style={{ w: w * 0.1, h: w * 0.06 }} /> : null}
      {foot === "monitor" ? <Base role="none" style={{ w: w * 0.3, h: Math.max(2, w * 0.014) }} /> : null}
      {foot === "laptop" ? <Base role="none" style={{ w: w * 1.16, h: Math.max(3, w * 0.022) }} /> : null}
    </Layout>
  );
};
