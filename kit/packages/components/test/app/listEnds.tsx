// A list that follows its end (`shouldFollowEnd`), filling its window, for the check of a window
// whose width and height change in one step (test/list_ends.py, T307). Every row's text takes one
// line in a wide window and two in a narrow one, so a change of width changes every row's height.
import type { FC } from "react";
import { render, TemplateList, type Fields } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "../../src/index.ts";

//
// Types.
//

interface Rec {
  readonly key: string;
  readonly text: string;
}

//
// Constants.
//

const RECORDS: readonly Rec[] = Array.from({ length: 200 }, (_, i) => ({
  key: `k${i}`,
  text: `${i + 1000}: a line of the conversation that is long enough to be cut in two when the window is narrow`,
}));

//
// Style.
//

const Page = tiwi(Column)`
  w-full
  h-full
  bg-surface-1
`;

const List = tiwi(TemplateList<Rec>)`
  grow
  min-h-0
  w-full
`;

const Line = tiwi.view`
  w-full
  px-2
`;

const Words = tiwi.text`
  w-full
  whitespace-normal
  text-[13px]
  leading-[20px]
`;

const Foot = tiwi.view`
  w-full
  h-10
`;

//
// Component.
//

const App: FC = () => (
  <Page>
    <List
      testID="ends"
      items={RECORDS}
      keyField="key"
      rowHeight={20}
      shouldFollowEnd
      initialScroll="end"
      row={(r: Fields<Rec>) => (
        <Line testID={`e-${r.key}`}>
          <Words>{r.text}</Words>
        </Line>
      )}
    />
    <Foot testID="foot" />
  </Page>
);

render(<App />);
