// One page of the window as it is drawn: its scroller, which starts at its top, with the area's tabs
// fixed over it. The window draws one; with the cover navigation, the one under it too (coverPages.tsx).
import { useState, type FC, type ReactNode, type Ref } from "react";
import type { HostNode, KeyDownEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { CrossFade } from "@rouge-kit/components";
import { PinnedTabs } from "./pinnedTabs.tsx";

//
// Constants.
//

const KEYS = ["*", "Backspace", "Escape", "Enter"];

// A new page cross-fades in place, as the tabs' words do (owner, 2027-01-02: "Yes we can
// crossblurfade the page too, it looks good, and easy to revert if it gets annoying."). `false` here
// takes it away.
const CROSS_FADES_PAGE = true;

//
// Props.
//

interface SettingsPageProps {
  /** Names the page: another one starts at its top, in a scroller of its own. */
  readonly pageKey: string;
  /** The control over the page; none where the area has no parts. */
  readonly tabs: ReactNode | undefined;
  /** Where the page starts, in points; its top without. */
  readonly initialScroll: number | undefined;
  readonly keysRef: Ref<HostNode> | undefined;
  readonly testID: string;
  readonly onKeyDown: (e: KeyDownEvent) => void;
  readonly onScrolled: (y: number) => void;
  readonly children: ReactNode;
}

//
// Style.
//

// What takes the keys typed with nothing clicked: everything but the search field.
const Keys = tiwi.view`
  flex
  flex-col
  grow
  min-h-0
  min-w-0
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

// The room the tabs take over the top of the page, their own space above them included: what is
// under them at rest is nothing.
const TabsRoom = tiwi.view`
  h-11
  shrink-0
`;

// The tabs come and go with the page: one with none takes them away on the same fade, and they come
// in with the next one that has them. Between two pages with tabs they stay.
const TabsFade = tiwi(CrossFade)`
  absolute
  top-0
  left-0
  right-0
  items-stretch
`;

// Fills that cross-fade's layer, as PageBox does, as high as the tabs' row.
const TabsBox = tiwi.view`
  relative
  w-[4000px]
  shrink
  min-w-0
  h-11
`;

// A page's space above its first item and below its last (spacing.md, "A page"); with tabs over
// it, what is above is under them.
const Content = tiwi.view`
  flex
  flex-col
  py-page
`;

//
// Component.
//

export const SettingsPage: FC<SettingsPageProps> = props => {
  const { pageKey, tabs, initialScroll, keysRef, testID, onKeyDown, onScrolled, children } = props;
  // Nothing is under the tabs until the page is scrolled.
  const [scrolled, setScrolled] = useState(() => (initialScroll == null ? undefined : pageKey));
  // Where this page started: what is said later moves nothing.
  const [start, setStart] = useState(() => ({ pageKey, offset: initialScroll }));
  if (start.pageKey !== pageKey) {
    setStart({ pageKey, offset: initialScroll });
  }

  const scroller = (
    <PageScroll key={pageKey} role="none" $under={tabs !== undefined} testID={`${testID}-scroll`} initialScroll={start.offset == null ? undefined : { offset: start.offset }}
      onScroll={({ y }) => { setScrolled(y > 0 ? pageKey : undefined); onScrolled(y); }}>
      {tabs !== undefined ? <TabsRoom role="none" /> : null}
      <Content role="none">{children}</Content>
    </PageScroll>
  );

  return (
    <>
      <Keys ref={keysRef} role="none" focusable keys={KEYS} onKeyDown={onKeyDown}>
        {CROSS_FADES_PAGE ? (
          <PageFade contentKey={pageKey} resize="instant">
            <PageBox role="none">{scroller}</PageBox>
          </PageFade>
        ) : scroller}
      </Keys>
      <TabsFade contentKey={tabs === undefined ? "none" : "tabs"} resize="instant">
        <TabsBox role="none">
          {tabs !== undefined ? <PinnedTabs isUnder={scrolled === pageKey} testID={`${testID}-pinned`}>{tabs}</PinnedTabs> : null}
        </TabsBox>
      </TabsFade>
    </>
  );
};
