// One page of the window (its name is in the window's header): its scroller, which starts at its
// top, with the area's tabs fixed over it. A new page cross-fades in place, as the tabs' words do
// (owner, 2027-01-02: "Yes we can crossblurfade the page too, it looks good").
import { useLayoutEffect, useRef, useState, type FC, type ReactNode } from "react";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column, CrossFade } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import { PinnedTabs } from "./pinnedTabs.tsx";

//
// Props.
//

interface SettingsPageProps {
  /** Names the page: another one starts at its top, in a scroller of its own. */
  readonly pageKey: string;
  /** What is shown on the same page, whose change starts at the top too. */
  readonly topKey: string | undefined;
  readonly label: Text;
  /** The control over the page; none where the area has no parts. */
  readonly tabs: ReactNode | undefined;
  readonly children: ReactNode;
}

//
// Style.
//

// The page, with the tabs over its top.
const Frame = tiwi.view`
  relative
  flex
  flex-col
  grow
  min-h-0
  w-full
  overflow-hidden
`;

// A new page's cross-fade takes the page's whole room.
const PageFade = tiwi(CrossFade)`
  grow
  min-h-0
  items-stretch
`;

// Fills the cross-fade's layer, which is as big as what it holds: wider than any window, and shrunk
// to the room there is.
const PageBox = tiwi.view`
  flex
  flex-col
  self-stretch
  w-[4000px]
  shrink
  min-w-0
  min-h-0
`;

// The page fades out at its bottom edge where there is more to scroll, and not at its end.
const PageScroll = tiwi.scroll`
  grow
  min-h-0
  w-full
  scroll-fade-e-10
  scroll-fade-min-e-0
  bounce-always-y

  ${{
    // The scroll bar starts under the tabs, as the content does at rest.
    under: "scroll-bar-inset-t-11",
  }}
`;

// The room the tabs take over the top of the page, their own space above them included.
const TabsRoom = tiwi.view`
  h-11
  shrink-0
`;

// A page's space above its first item and below its last (spacing.md, "A page").
const Content = tiwi(Column)`
  gap-section
  w-full
  max-w-[620px]
  self-center
  px-6
  py-page
`;

// The tabs come and go with the page: one with none takes them away on the same fade.
const TabsFade = tiwi(CrossFade)`
  absolute
  top-0
  left-0
  right-0
  items-stretch
`;

const TabsBox = tiwi.view`
  relative
  w-[4000px]
  shrink
  min-w-0
  h-11
`;

//
// Component.
//

export const SettingsPage: FC<SettingsPageProps> = props => {
  const { pageKey, topKey, label, tabs, children } = props;
  // Nothing is under the tabs until the page is scrolled.
  const [scrolled, setScrolled] = useState<string>();
  const scroller = useRef<HostNode>(null);

  useLayoutEffect(() => {
    if (scroller.current) {
      native.scrollTo(scroller.current, 0, 0);
    }
  }, [topKey]);

  return (
    <Frame role="none">
      <PageFade contentKey={pageKey} resize="instant">
        <PageBox role="none">
          <PageScroll key={pageKey} ref={scroller} role="none" $under={tabs !== undefined} testID="settings-scroll"
            onScroll={({ y }) => setScrolled(y > 0 ? pageKey : undefined)}>
            {tabs !== undefined ? <TabsRoom role="none" /> : null}
            <Content role="group" aria-label={label}>{children}</Content>
          </PageScroll>
        </PageBox>
      </PageFade>
      <TabsFade contentKey={tabs === undefined ? "none" : "tabs"} resize="instant">
        <TabsBox role="none">
          {tabs !== undefined ? <PinnedTabs isUnder={scrolled === pageKey}>{tabs}</PinnedTabs> : null}
        </TabsBox>
      </TabsFade>
    </Frame>
  );
};
