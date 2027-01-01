// A page below a strip of our own elements with cursors of their own (test/web_cursors.py): the
// pointer's shape over the page, and from the page to the window and back. A page's own picture too:
// while the pointer is on a box named "do-…", the app does what that box says.
import { useEffect, useState, type FC } from "react";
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

const Place = tiwi(Column)<{ $isShorter: boolean }>`
  w-180
  ${{ $isShorter: { true: "h-130", false: "h-140" } }}
`;

// Cuts the page off at 400 points, without changing its size.
const Clip = tiwi.view<{ $isClipped: boolean }>`
  relative
  overflow-hidden
  ${{ $isClipped: { true: "w-100", false: "w-180" } }}
`;

// Drawn over the page, at (500, 500) of it.
const Badge = tiwi.view`
  absolute
  left-[500px]
  top-[500px]
  w-4
  h-4
  bg-surface-2
`;

// Open elsewhere: nowhere near the pointer.
const Open = tiwi.view`
  w-8
  h-2
  bg-surface-2
`;

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

const App: FC = () => {
  const [state, setState] = useState(START);
  const [done, setDone] = useState("");

  useEffect(() => {
    if (!state.title.startsWith("do-")) return;
    const timer = setTimeout(() => setDone(state.title), 1500);
    return () => clearTimeout(timer);
  }, [state.title]);

  return (
    <Page>
      <Strip>
        <Plain testID="n-plain" />
        <Grab testID="n-grab" />
        <Words testID="n-text" />
      </Strip>
      <Clip $isClipped={done === "do-clip"}>
        <Place testID="page" $isShorter={done === "do-resize"}>
          <WebView src={ADDRESS} onStateChange={setState} />
        </Place>
        <Badge />
      </Clip>
      {done === "do-cover" && state.title === done && <Open overlay={{ anchor: "n-plain", side: "bottom", modal: false }} />}
      <Readout testID="out-title" role="status" aria-label={`out-title=${state.title}`}>{state.title}</Readout>
    </Page>
  );
};

render(<App />);
