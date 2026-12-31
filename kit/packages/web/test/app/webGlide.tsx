// A web view beside a long list (test/web_glide.py): the same stroke over each, so that the page's momentum can
// be set against the list's own glide. The engine is the stand-in, whose title ends in what it was given.
import { useState, type FC } from "react";
import { Column, Row } from "@rouge-kit/components";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { WebView, type WebViewState } from "../../src/index.ts";

//
// Constants.
//

const START: WebViewState = {
  url: "",
  title: "",
  isLoading: true,
  canGoBack: false,
  canGoForward: false,
};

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

const Panes = tiwi(Row)`
  flex-1
  min-h-0
  gap-2
`;

const Content = tiwi.view`
  w-full
  h-[100000px]
  shrink-0
  bg-surface-2
`;

const List = tiwi.scroll`
  w-48
  min-h-0
`;

const View = tiwi(WebView)`
  flex-1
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
      <Panes>
        <List testID="list">
          <Content testID="content" />
        </List>
        <View src="stand-in:wheel" testID="page" onStateChange={setState} />
      </Panes>
      <Readout testID="out-title" role="status" aria-label={`out-title=${state.title}`}>
        {state.title}
      </Readout>
    </Page>
  );
};

render(<App />);
