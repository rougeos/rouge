// Controls drawn over a bar that moves the window, from elsewhere in the tree (T3014, over_bar.py).
// `OVER_BAR` picks the layout:
//   overlap        a row after the window's bar, pulled up over it, with a button, a field and a
//                  selectable text;
//   scrolled       a page that scrolls from 8 points inside the bar, with a button at its top;
//   scrolled-down  the same, scrolled 14 points, so that part of the button is above the page;
//   behind         the other way round: a page that scrolls behind a bar drawn after it, which
//                  covers the page's button;
//   pulled         a long page that starts where the bar ends, until a button in the toolbar pulls
//                  it 8 points into the bar;
//   long, list     a long page of buttons, and a long list, under the bar (tests/bench/over_bar.py);
//   long-strip, list-strip  the same, each starting 8 points inside the bar.
// `count` says how many presses each button took.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import {
  Button,
  List,
  Text,
  TextInput,
  Toolbar,
  ToolbarTitle,
  WindowFrame,
} from "../../src/index.ts";

//
// Constants.
//

const ROWS = Array.from({ length: 1000 }, (_, i) => ({ id: String(i), title: `Row ${i}` }));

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

// A control of an app's own whose place the app also reads (`measure`).
const Measured = tiwi.view`
  w-[40px]
  h-[24px]
  bg-surface-2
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

// Starts where the bar ends.
const LongPage = tiwi.scroll`
  grow
  min-h-0
  w-full
`;

const ListBox = tiwi.view`
  flex
  flex-col
  grow
  min-h-0
`;

const StripBox = tiwi(ListBox)`
  -mt-2
`;

const LongContent = tiwi.view`
  flex
  flex-col
  shrink-0
  ps-[120px]
  items-start
  gap-1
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
  const count = (
    <Status>
      <Text testID="count">{String(presses)}</Text>
    </Status>
  );
  const button = (
    <Button testID="over-button" onPress={() => setPresses((n) => n + 1)}>
      Press
    </Button>
  );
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
  const [isPulled, setIsPulled] = useState(false);
  const rows = ROWS.map((row) => <Button key={row.id}>{row.title}</Button>);
  const list = <List label="Long list" testID="page" items={ROWS} />;
  const long = {
    long: (
      <LongPage testID="page">
        <LongContent>{rows}</LongContent>
      </LongPage>
    ),
    "long-strip": (
      <Page testID="page">
        <LongContent>{rows}</LongContent>
      </Page>
    ),
    list: <ListBox role="none">{list}</ListBox>,
    "list-strip": <StripBox role="none">{list}</StripBox>,
    pulled: (
      <LongPage testID="page" style={isPulled ? { mt: -8 } : undefined}>
        <LongContent>
          {button}
          {rows.slice(0, 100)}
        </LongContent>
      </LongPage>
    ),
  }[mode];
  return (
    <WindowFrame
      title="Over the bar"
      isAppWindow
      toolbar={
        <Toolbar>
          <ToolbarTitle>Over the bar</ToolbarTitle>
          {mode === "pulled" && (
            <Button testID="pull" onPress={() => setIsPulled(true)}>
              Pull up
            </Button>
          )}
        </Toolbar>
      }
    >
      {long ??
        (mode === "overlap" ? (
          <OverRow role="none" testID="over-row">
            {button}
            <FieldBox role="none">
              <TextInput testID="over-field" label="Field" />
            </FieldBox>
            <Text testID="over-text" className="select-text">
              Selectable words
            </Text>
            <Measured testID="over-measured" measure onPress={() => {}} />
          </OverRow>
        ) : (
          <Page testID="page" initialScroll={mode === "scrolled-down" ? { offset: 14 } : undefined}>
            <PageContent>{button}</PageContent>
          </Page>
        ))}
      {count}
    </WindowFrame>
  );
};

render(<App />);
