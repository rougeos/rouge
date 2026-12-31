// A real page beside a field of the app's own (test/web_page.py): the page tells what it saw in its title.
import { useState, type FC } from "react";
import { TextInput } from "@rouge-kit/components";
import { quit, render, Window } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { WebView, type WebViewState } from "../../src/index.ts";

//
// Constants.
//

const START: WebViewState = { url: "", title: "", isLoading: true, canGoBack: false, canGoForward: false };

//
// Style.
//

const Page = tiwi.view`
  w-full
  h-full
  flex-col
  p-4
  gap-2
`;

const Place = tiwi.view`
  w-96
  h-80
`;

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

const App: FC = () => {
  const [state, setState] = useState(START);
  const [text, setText] = useState("");

  return (
    <Page>
      <Place>
        <WebView src={process.env.WEB_START ?? "about:blank"} testID="page" onStateChange={setState} />
      </Place>
      <TextInput label="Field" testID="field" value={text} onChange={setText} />
      <Readout testID="out-title" role="status" aria-label={`out-title=${state.title}`}>{`title=${state.title}`}</Readout>
      <Readout testID="out-field" role="status" aria-label={`out-field=${text}`}>{`field=${text}`}</Readout>
    </Page>
  );
};

render(
  <Window title="Web page" initialSize={{ width: 440, height: 560 }} onClose={quit}>
    <App />
  </Window>,
);
