// The locked screen's pill: how loud, how bright, after a key for it (T2219). It is the bar's own pill
// (T194), and rests where that does; with no bar here to grow out of, it comes from above the screen's edge.
// Nothing is said of who plays or what.
import type { FC } from "react";
import { clockTop } from "@rouge-kit/lock-look";
import { OVERLAY_PILL } from "@rouge-kit/shell-menubar/overlay";
import { OverlayPill } from "@rouge-kit/shell-menubar/overlayPill";
import { tiwi } from "@rouge-kit/style";
import { useLevel } from "./useLevel.ts";

//
// Constants.
//

/** Its top under the desktop's bar, and here. */
const TOP = 36;

const { w: W, h: H, gap: GAP } = OVERLAY_PILL;

//
// Props.
//

interface LockLevelProps {
  /** The display's size. */
  readonly w: number;
  readonly h: number;
  readonly isResting: boolean;
}

//
// Style.
//

const Layout = tiwi.view`
  absolute
`;

//
// Component.
//

export const LockLevel: FC<LockLevelProps> = props => {
  const { w, h, isResting } = props;
  const { change, isShown } = useLevel(isResting);
  // On a low display it is higher, clear of the time.
  const top = Math.max(GAP, Math.min(TOP, clockTop(h) - GAP - H));

  // The picture at rest is a finished one: the pill is not in it, nor on its way out.
  if (isResting) {
    return undefined;
  }
  return (
    <Layout role="none" style={{ abs: [Math.round((w - W) / 2), 0], w: W }}>
      <OverlayPill change={change} isShown={isShown} from={{ x: W / 4, y: -H / 2, w: W / 2, h: H / 2 }} to={{ x: 0, y: top, w: W, h: H }} edgeTop={0} testID="lock-level" />
    </Layout>
  );
};
