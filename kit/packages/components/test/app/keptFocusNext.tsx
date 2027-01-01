// A page that gives way to another on a button's press, whose button of the same testID is switched
// off from the start (test/kept_focus.py, T3089): the one before had the keyboard, this one never
// had. And on the first page a button that switches itself off by its press, after which the app
// moves the keyboard elsewhere: it had it and does not have it. In both the app's next change
// follows before a frame is drawn: a change of a microtask is a batch of its own.
import { useLayoutEffect, useRef, useState, type FC } from "react";
import { native, render, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column } from "../../src/index.ts";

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

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

const Second: FC = () => {
  const actions = useRef<HostNode>(null);
  const [isReady, setReady] = useState(false);
  useLayoutEffect(() => {
    void native.focusFirst(actions);
    queueMicrotask(() => setReady(true));
  }, []);
  return (
    <Page key="second">
      <Column ref={actions}>
        <Button testID="back">Back</Button>
        <Button testID="next" isDisabled>Continue</Button>
      </Column>
      <Button testID="last">Last</Button>
      <Readout testID="out-ready" role="status" aria-label={`out-ready=${isReady ? "yes" : "no"}`}>Second</Readout>
    </Page>
  );
};

const First: FC<{ readonly onNext: () => void }> = props => {
  const { onNext } = props;
  const aside = useRef<HostNode>(null);
  const [isOff, setOff] = useState(false);
  useLayoutEffect(() => {
    if (isOff) queueMicrotask(() => void native.focusFirst(aside));
  }, [isOff]);
  return (
    <Page key="first">
      <Button testID="next" onPress={onNext}>Continue</Button>
      <Button testID="stay" isDisabled={isOff} onPress={() => setOff(true)}>Stay</Button>
      <Column ref={aside}>
        <Button testID="aside">Aside</Button>
      </Column>
      <Readout testID="out-off" role="status" aria-label={`out-off=${isOff ? "yes" : "no"}`}>Stay</Readout>
    </Page>
  );
};

const App: FC = () => {
  const [isSecond, setSecond] = useState(false);
  return isSecond ? <Second /> : <First onNext={() => setSecond(true)} />;
};

render(<App />);
