// A web view in a row that scrolls sideways (test/web_strokes.py): a stroke that the page has no use for
// scrolls the row, as a stroke beside the page does. The engine is the stand-in, whose address says which it is.
import { useState, type FC } from "react";
import { Button, Column, Row } from "@rouge-kit/components";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { WebView, type WebViewState } from "../../src/index.ts";

//
// Constants.
//

const START: WebViewState = { url: "", title: "", isLoading: true, canGoBack: false, canGoForward: false };

//
// Style.
//

const Page = tiwi(Column)`
  w-full
  h-full
  p-4
  gap-2
  bg-surface-1
`;

const Content = tiwi(Row)`
  w-320
  shrink-0
  gap-2
`;

// Wide enough that its middle stays in the row's own place when the row has gone on by a stroke and its glide,
// which is up to some 330 points: the pointer is put there, and beside the row no stroke is heard.
const Place = tiwi.view`
  w-192
  h-48
`;

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

const App: FC = () => {
  const [src, setSrc] = useState("stand-in:frees");
  const [hasFreeStrokes, setHasFreeStrokes] = useState(true);
  const [state, setState] = useState(START);

  return (
    <Page>
      <Row>
        <Button testID="keeps" onPress={() => setSrc("stand-in:keeps")}>Keeps</Button>
        <Button testID="watch" onPress={() => setHasFreeStrokes((has) => !has)}>Watch</Button>
      </Row>
      <scroll horizontal testID="row">
        <Content>
          <Place>
            <WebView src={src} hasFreeStrokes={hasFreeStrokes} testID="page" onStateChange={setState} />
          </Place>
        </Content>
      </scroll>
      <Readout testID="out-title" role="status" aria-label={`out-title=${state.title}`}>{state.title}</Readout>
    </Page>
  );
};

render(<App />);
