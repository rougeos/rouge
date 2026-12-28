// A recovery key that the framework draws (test/recovery_key.py, T1984): the call that makes it, the part
// that shows it, on the page or in a window of its own, and each way that it is wiped. `Look`: what the
// native part says of it.
import { useState, type FC } from "react";
import { render, usePassword, Window } from "@rouge-kit/react";
import { loadHost } from "@rouge-kit/react/platform";
import { tiwi } from "@rouge-kit/style";
import { accountsService, type AccountChange, type RecoveryKeyOffer } from "@rouge-kit/system";
import { Button, Column, PasswordInput, RecoveryKeyText, Row, Text } from "../../src/index.ts";

//
// Constants.
//

const REVISION = 7;

//
// Props.
//

type Place = "nowhere" | "page" | "window" | "clipped" | "sliver" | "paragraph" | "described";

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
  gap-3
  p-6
  bg-surface-1
`;

// Lower than what stands above the key in it: the key is in the tree and none of it is seen.
const Clip = tiwi(Column)`
  h-4
  shrink-0
  overflow-hidden
`;

const Above = tiwi.view`
  h-8
  shrink-0
`;

// Lower than the key's one line: a part of it is seen.
const Sliver = tiwi(Column)`
  h-2
  shrink-0
  overflow-hidden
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
  const [offer, setOffer] = useState<RecoveryKeyOffer<AccountChange>>();
  const [place, setPlace] = useState<Place>("nowhere");
  const [isTwice, setIsTwice] = useState(false);
  const [ends, setEnds] = useState<readonly string[]>([]);
  const [isLapsed, setIsLapsed] = useState(false);
  const [number, setNumber] = useState<number>();
  const [isDrawn, setIsDrawn] = useState(false);
  const [stop, setStop] = useState<AbortController>();
  const current = usePassword();

  const said = (end: object) => setEnds(before => [...before, JSON.stringify(end)]);
  const ask = async () => {
    const stopping = new AbortController();
    setStop(stopping);
    setPlace("nowhere");
    setIsLapsed(false);
    const end = await accountsService.protect({ revision: REVISION, password: current }, { signal: stopping.signal });
    if (end.kind !== "key") return said(end);
    setOffer(end);
    setNumber(end.recoveryKey.wire().recovery_key);
    void end.lapsed.then(() => setIsLapsed(true));
    said({ kind: end.kind });
  };
  const show = (where: Place) => setPlace(before => (before === where ? "nowhere" : where));
  const look = () => setIsDrawn(number !== undefined && (loadHost().recoveryKeyDrawn?.(number) ?? false));
  const reload = () => (globalThis as any).__kitWindow.mounted.reloading()();
  const shown = offer && <RecoveryKeyText of={offer.recoveryKey} testID="key" />;

  return (
    <>
      <Window id="main" title="Main" onClose={() => undefined}>
        <Page>
          <PasswordInput testID="current" label="Current" password={current} />
          <Row>
            <Button testID="do-ask" onPress={ask}>Ask</Button>
            <Button testID="do-page" onPress={() => show("page")}>Page</Button>
            <Button testID="do-clipped" onPress={() => show("clipped")}>Clipped</Button>
            <Button testID="do-sliver" onPress={() => show("sliver")}>Sliver</Button>
            <Button testID="do-paragraph" onPress={() => show("paragraph")}>Paragraph</Button>
            <Button testID="do-described" onPress={() => show("described")}>Described</Button>
            <Button testID="do-twice" onPress={() => setIsTwice(before => !before)}>Twice</Button>
            <Button testID="do-window" onPress={() => show("window")}>Window</Button>
            <Button testID="do-confirm" onPress={() => offer?.confirm().then(said)}>Confirm</Button>
            <Button testID="do-leave" onPress={() => offer?.leave()}>Leave</Button>
            <Button testID="do-stop" onPress={() => stop?.abort()}>Stop</Button>
            <Button testID="do-reload" onPress={reload}>Reload</Button>
            <Button testID="do-look" onPress={look}>Look</Button>
          </Row>
          {place === "page" ? shown : undefined}
          {isTwice && offer ? <RecoveryKeyText of={offer.recoveryKey} testID="twice" /> : undefined}
          {place === "clipped" ? (
            <Clip>
              <Above />
              {shown}
            </Clip>
          ) : undefined}
          {place === "sliver" ? <Sliver>{shown}</Sliver> : undefined}
          {/* A text with texts inside is drawn as one paragraph, which the key is no part of. */}
          {place === "paragraph" && offer ? (
            <Text recoveryKey={offer.recoveryKey}>
              <Text>Your key</Text>
            </Text>
          ) : undefined}
          {place === "described" && offer ? (
            <Text testID="described" recoveryKey={offer.recoveryKey} aria-description="The app's own words" />
          ) : undefined}
          <Out id="ends" value={`${ends.length}`} />
          <Out id="end" value={ends.at(-1) ?? "none"} />
          <Out id="lapsed" value={isLapsed ? "yes" : "no"} />
          <Out id="forgotten" value={offer?.recoveryKey.isForgotten ? "yes" : "no"} />
          <Out id="drawn" value={isDrawn ? "yes" : "no"} />
        </Page>
      </Window>
      {place === "window" ? (
        <Window id="key" title="Key" initialContentSize={{ width: 520, height: 160 }} onClose={() => setPlace("nowhere")}>
          {shown}
        </Window>
      ) : undefined}
    </>
  );
};

render(<App />);
