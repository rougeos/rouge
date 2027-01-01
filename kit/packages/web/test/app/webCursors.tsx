// A page below a strip of our own elements with cursors of their own (test/web_cursors.py): the
// pointer's shape over the page, and from the page to the window and back.
import { useState, type FC } from "react";
import { Column, Row } from "@rouge-kit/components";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { WebView, type WebViewState } from "../../src/index.ts";

//
// Constants.
//

const ADDRESS = process.env.WEB_START ?? "stand-in:shown";
const START: WebViewState = { url: "", title: "", isLoading: true, canGoBack: false, canGoForward: false };

//
// Style.
//

const Page = tiwi(Column)`
  w-full
  h-full
  bg-surface-1
`;

const Strip = tiwi(Row)`
  h-16
  gap-2
  p-2
`;

const Plain = tiwi.view`
  w-24
  h-12
  bg-surface-2
`;

const Grab = tiwi.view`
  w-24
  h-12
  bg-surface-2
  cursor-grab
`;

const Words = tiwi.view`
  w-24
  h-12
  bg-surface-2
  cursor-text
`;

const Place = tiwi.view`
  w-180
  h-140
`;

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

const App: FC = () => {
  const [state, setState] = useState(START);

  return (
    <Page>
      <Strip>
        <Plain testID="n-plain" />
        <Grab testID="n-grab" />
        <Words testID="n-text" />
      </Strip>
      <Place testID="page">
        <WebView src={ADDRESS} onStateChange={setState} />
      </Place>
      <Readout testID="out-title" role="status" aria-label={`out-title=${state.title}`}>{state.title}</Readout>
    </Page>
  );
};

render(<App />);
