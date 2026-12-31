// An area's tabs, fixed over the top of its page, which scrolls under them (T372; owner,
// 2026-12-31: "Let's try maybe a progressive blur with the tabs fixed?"). Behind them, once something
// is under them: `blur`, a blur that grows from nothing at its bottom edge to its full strength at
// the top, or `material`, the window's material with a hairline under it, to compare.
//
// The renderer has one radius for a blur and no mask, so `blur` is drawn in steps: strips that share
// the top edge, each shorter and stronger than the one before, so that their radii add up toward the
// top, and a tint of the page's color fading down over them hides the steps.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

// Tallest and weakest first, so that each strip blurs what the ones before it drew. The radii add
// as their squares: about 1, 2, 4, 7 and 12 points from the bottom edge up.
const STEPS = [[68, 1], [58, 2], [48, 3], [38, 6], [26, 10]] as const;

export type TabsBack = "blur" | "material";

//
// Props.
//

interface PinnedTabsProps {
  readonly back: TabsBack;
  /** Something of the page is under the tabs: before that nothing is drawn behind them. */
  readonly isUnder: boolean;
  readonly testID: string;
  readonly children: ReactNode;
}

//
// Style.
//

const Layout = tiwi.view`
  absolute
  top-0
  left-0
  right-0
`;

const Back = tiwi.view`
  absolute
  top-0
  left-0
  right-0
  opacity-0
  motion-state

  ${{
    shown: "opacity-100",
  }}
`;

const Strip = tiwi.view`
  absolute
  top-0
  left-0
  right-0
`;

const Tint = tiwi.view`
  absolute
  top-0
  left-0
  right-0
  h-[68px]
  bg-linear-to-b
  from-window-content
  to-window-content/0
`;

const Plain = tiwi.view`
  h-11
  border-b
  border-line-1
  bg-material
  backdrop-material
`;

// The tabs themselves, in the middle, over whatever is behind them.
const TabsRow = tiwi.view`
  relative
  flex
  flex-row
  justify-center
  items-center
  w-full
  h-11
  px-6
`;

//
// Component.
//

export const PinnedTabs: FC<PinnedTabsProps> = props => {
  const { back, isUnder, testID, children } = props;

  return (
    <Layout role="none" testID={testID}>
      <Back role="none" $shown={isUnder} testID={`${testID}-${back}`}>
        {back === "blur" ? (
          <>
            {STEPS.map(([h, blur]) => <Strip key={h} role="none" style={{ h, bblur: blur }} />)}
            <Tint role="none" />
          </>
        ) : <Plain role="none" />}
      </Back>
      <TabsRow role="none">{children}</TabsRow>
    </Layout>
  );
};
