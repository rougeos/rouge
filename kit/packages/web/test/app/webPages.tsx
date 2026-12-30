// Web pages that are objects (test/web_view.py with the stand-in engine, test/web_real.py with the real one):
// one page that moves between two places, is taken away from both and closed, and what the app knows of it.
import { useState, type FC } from "react";
import { Button, Column, Row } from "@rouge-kit/components";
import { quit, render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { openWebPage, useWebState, WebView, type WebPage } from "../../src/index.ts";

//
// Constants.
//

const START = process.env.WEB_START ?? "stand-in:shown";
const NEXT = process.env.WEB_NEXT ?? "stand-in:shown,next";

//
// Props.
//

interface OutProps {
  readonly id: string;
  readonly value: string;
}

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

const Line = tiwi(Row)`
  gap-2
`;

const Place = tiwi.view`
  w-80
  h-64
`;

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, value } = props;
  return <Readout testID={`out-${id}`} role="status" aria-label={`out-${id}=${value}`}>{`${id}=${value}`}</Readout>;
};

const App: FC = () => {
  const [closings, setClosings] = useState(0);
  const [page] = useState<WebPage>(() => openWebPage({ address: START, onClosed: () => setClosings((n) => n + 1) }));
  const [place, setPlace] = useState<"left" | "right" | "none">("left");
  const [hasSecond, setHasSecond] = useState(false);
  const { address, title, life, canGoBack, canGoForward, pending, error } = useWebState(page);

  return (
    <Page>
      <Line>
        <Button testID="move" onPress={() => setPlace((p) => (p === "left" ? "right" : "left"))}>Move</Button>
        <Button testID="away" onPress={() => setPlace((p) => (p === "none" ? "left" : "none"))}>Away</Button>
        <Button testID="second" onPress={() => setHasSecond((has) => !has)}>Second</Button>
        <Button testID="go" onPress={() => page.go(NEXT)}>Go</Button>
        <Button testID="back" onPress={() => page.back()}>Back</Button>
        <Button testID="forward" onPress={() => page.forward()}>Forward</Button>
        <Button testID="close" onPress={() => page.close()}>Close</Button>
        <Button testID="quit" onPress={() => quit()}>Quit</Button>
      </Line>
      <Line>
        <Place testID="left">{place === "left" ? <WebView page={page} testID="in-left" /> : undefined}</Place>
        <Place testID="right">{place === "right" ? <WebView page={page} testID="in-right" /> : undefined}</Place>
      </Line>
      <Place testID="other">{hasSecond ? <WebView page={page} testID="in-other" /> : undefined}</Place>
      <Out id="address" value={address} />
      <Out id="title" value={title} />
      <Out id="life" value={life} />
      <Out id="history" value={`${canGoBack ? "back" : "-"} ${canGoForward ? "forward" : "-"}`} />
      <Out id="pending" value={pending?.address ?? "-"} />
      <Out id="error" value={error?.reason ?? "-"} />
      <Out id="closings" value={String(closings)} />
    </Page>
  );
};

render(<App />);
