// The scroll fade (test/fade.py; packages/style/README.md, "Scroll fade"): scrollers of solid
// black content on white, so that a picture of each reads the fade's length at each end, and a
// sidebar with the fade for the keyboard's reveal.
//   fd-tall     400 pt tall, 2000 pt of content: the full fade is the cap, 40.
//   fd-short    250 pt tall: the full fade is 12% of it, 30.
//   fd-fits     content as tall as the scroller: nothing to scroll, the two minimums.
//   fd-custom   its end sized by classes: cap 24, minimum 2, reveal 48.
//   fd-zero     a minimum of 0: a hard edge at rest.
//   fd-inset    its end fade ends 16 pt before the edge (scroll-fade-inset-e-4): clear below.
//   fd-plain    no fade: hard edges.
//   fd-x        horizontal, 300 pt wide, 1500 pt of content.
//   fd-sidebar  a sidebar with the fade, 420 pt tall; fd-flat the same without (the cost
//               measurement, tests/bench/scroll_fade.py).
//   fd-win      a unified window, 260 by 300, with a faded sidebar beside the content panel
//               (fd-win-panel fills the panel); fd-win-flat the same window without the fade,
//               its pane padded 4 points at the top as an app's is today (T167).
import type { FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Sidebar, WindowContent, WindowFrame, type SidebarSection } from "../../src/index.ts";

//
// Constants.
//

const SECTIONS: SidebarSection[] = Array.from({ length: 6 }, (_, s) => ({
  id: `s${s}`, title: `Section ${s + 1}`,
  items: Array.from({ length: 8 }, (_, i) => ({ id: `r${s}-${i}`, label: `Row ${s + 1}.${i + 1}` })),
}));

//
// Props.
//

interface WinProps {
  readonly hasFade: boolean;
  readonly testID: string;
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
  ${{ padded: "pt-1" }}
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
  const { hasFade, testID } = props;
  return (
    <WindowFrame title="Window" layout="unified" width={260} height={300} testID={testID}>
      <WinBody role="none">
        <SidebarPane role="none" $padded={!hasFade}>
          <Sidebar label="Window" sections={SECTIONS} scrollFade={hasFade} testID={`${testID}-sidebar`} />
        </SidebarPane>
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
      </Stack>
      <Stack>
        <PlainScroll testID="fd-plain"><TallContent /></PlainScroll>
        <ZeroFade testID="fd-zero"><TallContent /></ZeroFade>
        <InsetFade testID="fd-inset"><TallContent /></InsetFade>
      </Stack>
      <Stack>
        <Line>
          <Stack>
            <Sideways testID="fd-x" horizontal><WideContent /></Sideways>
            <SidebarBox>
              <Sidebar label="Fade" sections={SECTIONS} defaultSelected="r0-2" scrollFade testID="fd-sidebar" />
            </SidebarBox>
          </Stack>
          <SidebarBox>
            <Sidebar label="Flat" sections={SECTIONS} defaultSelected="r0-2" testID="fd-flat" />
          </SidebarBox>
        </Line>
        <Line>
          <Win hasFade testID="fd-win" />
          <Win hasFade={false} testID="fd-win-flat" />
        </Line>
      </Stack>
    </Page>
  );
};

render(<App />);
