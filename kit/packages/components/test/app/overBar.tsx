// Controls drawn over a bar that moves the window, from elsewhere in the tree (T3014, over_bar.py).
// `OVER_BAR` picks the layout:
//   overlap        a row after the window's bar, pulled up over it, with a button, a field and a
//                  selectable text;
//   scrolled       a page that scrolls from 8 points inside the bar, with a button at its top;
//   scrolled-down  the same, scrolled 20 points, so that part of the button is above the page;
//   behind         the other way round: a page that scrolls behind a bar drawn after it, which
//                  covers the page's button.
// `count` says how many presses each button took.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Text, TextInput, Toolbar, ToolbarTitle, WindowFrame } from "../../src/index.ts";

//
// Style.
//

const Root = tiwi.view`
  flex
  flex-col
  w-full
  h-full
`;

// Pulled up by the bar's own height, so that it lies over the bar.
const OverRow = tiwi.view`
  flex
  flex-row
  items-center
  gap-3
  shrink-0
  -mt-[45px]
  h-[45px]
  ps-[120px]
`;

const FieldBox = tiwi.view`
  w-[140px]
`;

// Starts 8 points inside the bar.
const Page = tiwi.scroll`
  grow
  min-h-0
  w-full
  -mt-2
`;

const PageContent = tiwi.view`
  flex
  flex-col
  shrink-0
  h-[1000px]
  ps-[120px]
  items-start
`;

// A page that fills the window, with the bar drawn over it.
const BehindPage = tiwi.scroll`
  w-full
  h-full
`;

const BehindContent = tiwi.view`
  flex
  flex-col
  shrink-0
  h-[1000px]
  ps-[120px]
  pt-1
  items-start
`;

const BehindBar = tiwi.view`
  absolute
  top-0
  inset-x-0
  h-[44px]
  bg-surface-2
`;

const Status = tiwi.view`
  absolute
  bottom-2
  start-2
`;

//
// Component.
//

const App: FC = () => {
  const mode = process.env.OVER_BAR ?? "overlap";
  const [presses, setPresses] = useState(0);
  const count = <Status><Text testID="count">{String(presses)}</Text></Status>;
  const button = <Button testID="over-button" onPress={() => setPresses(n => n + 1)}>Press</Button>;
  if (mode === "behind") {
    return (
      <Root windowRadius={18}>
        <BehindPage testID="page">
          <BehindContent>{button}</BehindContent>
        </BehindPage>
        <BehindBar testID="bar" movesWindow />
        {count}
      </Root>
    );
  }
  return (
    <WindowFrame title="Over the bar" isAppWindow toolbar={<Toolbar><ToolbarTitle>Over the bar</ToolbarTitle></Toolbar>}>
      {mode === "overlap" ? (
        <OverRow role="none" testID="over-row">
          {button}
          <FieldBox role="none"><TextInput testID="over-field" label="Field" /></FieldBox>
          <Text testID="over-text" className="select-text">Selectable words</Text>
        </OverRow>
      ) : (
        <Page testID="page" initialScroll={mode === "scrolled-down" ? { offset: 20 } : undefined}>
          <PageContent>{button}</PageContent>
        </Page>
      )}
      {count}
    </WindowFrame>
  );
};

render(<App />);
