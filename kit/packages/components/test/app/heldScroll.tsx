// A click held behind a slow answer, then a scroll at once (test/held_scroll.py; T444). The stall
// box makes the app work for 150 ms, so that a click made right after it is held until the app
// has answered; the list's rows each say which was pressed last, in the readout. The list is long
// enough for any flick's glide, and the check reads how far it moved from the content's top.
import { useState, type FC } from "react";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const STALL_MS = 150;
const ROWS = Array.from({ length: 600 }, (_, i) => i);

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-2
  p-2
  w-full
  h-full
  bg-surface-1
`;

const Stall = tiwi.view`
  w-24
  h-6
  shrink-0
  rounded-md
  bg-fill-3
`;

const Readout = tiwi.text`
  text-xs
`;

const Scroller = tiwi.scroll`
  grow
  min-h-0
  w-full
`;

const Content = tiwi.view`
  flex
  flex-col
  w-full
  shrink-0
`;

const Row = tiwi.view`
  w-full
  h-[40px]
  shrink-0
`;

//
// Component.
//

const App: FC = () => {
  const [pressed, setPressed] = useState(-1);
  const onStall = () => {
    const until = performance.now() + STALL_MS;
    while (performance.now() < until) {
      // The app's work before it answers.
    }
  };
  const readout = `hs-pressed=${pressed}`;
  return (
    <Page>
      <Stall testID="hs-stall" role="button" aria-label="Stall" onPress={onStall} />
      <Readout testID="hs-pressed" role="status" aria-label={readout}>{readout}</Readout>
      <Scroller testID="hs-scroll">
        <Content testID="hs-content">
          {ROWS.map(i => (
            <Row key={i} role="button" aria-label={`Row ${i}`} onPress={() => setPressed(i)} />
          ))}
        </Content>
      </Scroller>
    </Page>
  );
};

render(<App />);
