// A page that gives way to another on a button's press, whose button of the same testID is switched
// off from the start (test/kept_focus.py, T3089): the one before had the keyboard, this one never
// had. The app answers with a second change before a frame is drawn, as a panel that takes the
// focus does.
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
  const back = useRef<HostNode>(null);
  const [isReady, setReady] = useState(false);
  useLayoutEffect(() => {
    if (back.current) native.focus(back.current);
    setReady(true);
  }, []);
  return (
    <Page key="second">
      <Button testID="back">Back</Button>
      <Button testID="next" isDisabled>Continue</Button>
      <Button testID="last">Last</Button>
      <Readout testID="out-ready" role="status" aria-label={`out-ready=${isReady ? "yes" : "no"}`}>Second</Readout>
    </Page>
  );
};

const App: FC = () => {
  const [isSecond, setSecond] = useState(false);
  return isSecond ? <Second /> : (
    <Page key="first">
      <Button testID="next" onPress={() => setSecond(true)}>Continue</Button>
    </Page>
  );
};

render(<App />);
