// Web pages that are objects (test/web_view.py with the stand-in engine, test/web_real.py with the real one):
// one page that moves between two places, is taken away from both and closed, and what the app knows of it.
import { useRef, useState, type FC } from "react";
import { Button, Column, Row } from "@rouge-kit/components";
import { quit, render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { openWebPage, useWebPage, useWebState, WebView, type WebOffer, type WebPage } from "../../src/index.ts";

//
// Constants.
//

const START = process.env.WEB_START ?? "stand-in:shown";
const NEXT = process.env.WEB_NEXT ?? "stand-in:shown,next";
// One that is not loaded, one that never answers, and a page that leaves by itself for one that is not loaded.
const REFUSED = process.env.WEB_REFUSED ?? "stand-in:refuses";
const SLOW = process.env.WEB_SLOW ?? "stand-in:hangs";
const ASTRAY = process.env.WEB_ASTRAY ?? "stand-in:astray";

//
// Props.
//

interface OwnProps {
  readonly address: string;
  readonly onClosed: () => void;
}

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

// A page of a component's own: opened with it, closed with it.
const Own: FC<OwnProps> = props => {
  const { address, onClosed } = props;
  const page = useWebPage({ address, onClosed });
  const { address: at } = useWebState(page);
  return (
    <>
      <WebView page={page} testID="in-own" />
      <Out id="own" value={at} />
    </>
  );
};

const App: FC = () => {
  const [hasOwn, setOwn] = useState(false);
  const [ownAddress, setOwnAddress] = useState("stand-in:own");
  const [ownClosings, setOwnClosings] = useState(0);
  const [closings, setClosings] = useState(0);
  const [offers, setOffers] = useState(0);
  const [opened, setOpened] = useState<WebPage | undefined>(undefined);
  // Whether the next new page is taken. One that is not is refused.
  const [isTaking, setTaking] = useState(false);
  const taking = useRef(isTaking);
  taking.current = isTaking;
  const onNewPage = (offer: WebOffer) => {
    setOffers((n) => n + 1);
    if (taking.current) {
      setOpened(offer.accept());
    }
  };
  const [page] = useState<WebPage>(() => openWebPage({ address: START, onClosed: () => setClosings((n) => n + 1), onNewPage }));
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
        <Button testID="opens" onPress={() => page.go("stand-in:shown,opens")}>Opens</Button>
        <Button testID="back" onPress={() => page.back()}>Back</Button>
        <Button testID="forward" onPress={() => page.forward()}>Forward</Button>
        <Button testID="close" onPress={() => { page.close(); opened?.close(); }}>Close</Button>
        <Button testID="taking" onPress={() => setTaking((is) => !is)}>Take new pages</Button>
        <Button testID="quit" onPress={() => quit()}>Quit</Button>
      </Line>
      <Line>
        <Button testID="own" onPress={() => setOwn((has) => !has)}>Own</Button>
        <Button testID="own-next" onPress={() => setOwnAddress("stand-in:own,next")}>Own next</Button>
        <Button testID="refused" onPress={() => page.go(REFUSED)}>Refused</Button>
        <Button testID="slow" onPress={() => page.go(SLOW)}>Slow</Button>
        <Button testID="astray" onPress={() => page.go(ASTRAY)}>Astray</Button>
        <Button testID="stop" onPress={() => page.stop()}>Stop</Button>
      </Line>
      <Line>
        <Place testID="left">{place === "left" ? <WebView page={page} testID="in-left" /> : undefined}</Place>
        <Place testID="right">{place === "right" ? <WebView page={page} testID="in-right" /> : undefined}</Place>
      </Line>
      <Line>
        <Place testID="other">
          {hasSecond ? <WebView page={page} testID="in-other" /> : undefined}
          {hasOwn ? <Own address={ownAddress} onClosed={() => setOwnClosings((n) => n + 1)} /> : undefined}
        </Place>
        <Place testID="opened">{opened ? <WebView page={opened} testID="in-opened" /> : undefined}</Place>
      </Line>
      <Out id="address" value={address} />
      <Out id="title" value={title} />
      <Out id="life" value={life} />
      <Out id="history" value={`${canGoBack ? "back" : "-"} ${canGoForward ? "forward" : "-"}`} />
      <Out id="pending" value={pending?.address ?? "-"} />
      <Out id="error" value={error?.reason ?? "-"} />
      <Out id="error-at" value={error?.address ?? "-"} />
      <Out id="closings" value={String(closings)} />
      <Out id="offers" value={String(offers)} />
      <Out id="own-closings" value={String(ownClosings)} />
    </Page>
  );
};

render(<App />);
