// The scroll fade (test/fade.py; packages/style/README.md, "Scroll fade"): scrollers of solid
// black content on white, so that a picture of each reads the fade's length at each end, and the
// Sidebar, which always has the fade.
//   fd-tall     400 pt tall, 2000 pt of content: the full fade is the cap, 40.
//   fd-short    250 pt tall: the full fade is 12% of it, 30.
//   fd-fits     content as tall as the scroller: nothing to scroll, the two minimums.
//   fd-custom   its end sized by classes: cap 24, minimum 2, reveal 48.
//   fd-zero     a minimum of 0: a hard edge at rest.
//   fd-inset    its end fade ends 16 pt before the edge (scroll-fade-inset-e-4): clear below.
//   fd-plain    no fade: hard edges.
//   fd-x        horizontal, 300 pt wide, 1500 pt of content.
//   fd-sidebar  a sidebar outside a window, 420 pt tall.
//   fd-list     a plain List, 200 pt tall: no fade, its bar level with its first and last rows.
//   fd-win-list a unified window as fd-win below, its sidebar a List that is one (isInSidebar).
//   fd-win      a unified window, 260 by 300, with a sidebar beside the content panel
//               (fd-win-panel fills the panel); fd-win-level the same window, its sidebar with
//               7 points above its first row, as the Tasks app's (T150, T539).
// fd-tall and fd-plain are also the cost measurement's (tests/bench/scroll_fade.py).
import type { FC, ReactNode } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { List, Sidebar, WindowContent, WindowFrame, type SidebarSection } from "../../src/index.ts";

//
// Constants.
//

const SECTIONS: SidebarSection[] = Array.from({ length: 6 }, (_, s) => ({
  id: `s${s}`, title: `Section ${s + 1}`,
  items: Array.from({ length: 8 }, (_, i) => ({ id: `r${s}-${i}`, label: `Row ${s + 1}.${i + 1}` })),
}));

const ITEMS = Array.from({ length: 48 }, (_, i) => ({ id: `r${i}`, title: `Row ${i + 1}` }));

//
// Props.
//

interface WinProps {
  readonly testID: string;
  readonly children: ReactNode;
}

//
// Style.
//

const WinBody = tiwi.view`
  flex
  flex-row
  w-full
  h-full
  min-h-0
`;

const SidebarPane = tiwi.view`
  flex
  flex-col
  w-[150px]
  shrink-0
  h-full
`;

const Panel = tiwi.view`
  w-full
  h-full
`;

const Page = tiwi.view`
  flex
  flex-row
  gap-6
  p-6
  bg-white
  w-full
  h-full
`;

const Stack = tiwi.view`
  flex
  flex-col
  gap-6
`;

const Line = tiwi.view`
  flex
  flex-row
  gap-6
`;

const TallFade = tiwi.scroll`
  w-[120px]
  h-[400px]
  shrink-0
  scroll-fade
`;

const ShortFade = tiwi.scroll`
  w-[120px]
  h-[250px]
  shrink-0
  scroll-fade
`;

const FitsFade = tiwi.scroll`
  w-[120px]
  h-[200px]
  shrink-0
  scroll-fade
`;

const CustomFade = tiwi.scroll`
  w-[120px]
  h-[400px]
  shrink-0
  scroll-fade
  scroll-fade-e-6
  scroll-fade-min-e-0.5
  scroll-fade-reveal-e-12
`;

const PlainScroll = tiwi.scroll`
  w-[120px]
  h-[400px]
  shrink-0
`;

const ZeroFade = tiwi.scroll`
  w-[120px]
  h-[200px]
  shrink-0
  scroll-fade
  scroll-fade-min-0
`;

const InsetFade = tiwi.scroll`
  w-[120px]
  h-[200px]
  shrink-0
  scroll-fade
  scroll-fade-inset-e-4
`;

const Sideways = tiwi.scroll`
  w-[300px]
  h-[60px]
  shrink-0
  scroll-fade
`;

const TallContent = tiwi.view`
  w-full
  h-[2000px]
  shrink-0
  bg-black
`;

const FittingContent = tiwi.view`
  w-full
  h-[200px]
  shrink-0
  bg-black
`;

const WideContent = tiwi.view`
  w-[1500px]
  h-full
  shrink-0
  bg-black
`;

const ListBox = tiwi.view`
  flex
  flex-col
  w-[120px]
  h-[200px]
  shrink-0
`;

const SidebarBox = tiwi.view`
  flex
  flex-col
  w-[220px]
  h-[420px]
  shrink-0
  bg-surface-1
`;

//
// Component.
//

const Win: FC<WinProps> = props => {
  const { testID, children } = props;
  return (
    <WindowFrame title="Window" layout="unified" width={260} height={300} testID={testID}>
      <WinBody role="none">
        <SidebarPane role="none">{children}</SidebarPane>
        <WindowContent><Panel role="group" testID={`${testID}-panel`} /></WindowContent>
      </WinBody>
    </WindowFrame>
  );
};

const App: FC = () => {
  return (
    <Page>
      <Stack>
        <TallFade testID="fd-tall"><TallContent /></TallFade>
      </Stack>
      <Stack>
        <ShortFade testID="fd-short"><TallContent /></ShortFade>
        <FitsFade testID="fd-fits"><FittingContent /></FitsFade>
      </Stack>
      <Stack>
        <CustomFade testID="fd-custom"><TallContent /></CustomFade>
        <ListBox role="group" testID="fd-list"><List label="List" items={ITEMS} testID="fd-list-rows" /></ListBox>
      </Stack>
      <Stack>
        <PlainScroll testID="fd-plain"><TallContent /></PlainScroll>
        <ZeroFade testID="fd-zero"><TallContent /></ZeroFade>
        <InsetFade testID="fd-inset"><TallContent /></InsetFade>
      </Stack>
      <Stack>
        <Sideways testID="fd-x" horizontal><WideContent /></Sideways>
        <Line>
          <SidebarBox>
            <Sidebar label="Fade" sections={SECTIONS} defaultSelected="r0-2" testID="fd-sidebar" />
          </SidebarBox>
          <Win testID="fd-win-list"><List label="Window" items={ITEMS} isInSidebar testID="fd-win-list-sidebar" /></Win>
        </Line>
        <Line>
          <Win testID="fd-win"><Sidebar label="Window" sections={SECTIONS} testID="fd-win-sidebar" /></Win>
          <Win testID="fd-win-level"><Sidebar label="Window" sections={SECTIONS} topInset={7} testID="fd-win-level-sidebar" /></Win>
        </Line>
      </Stack>
    </Page>
  );
};

render(<App />);
