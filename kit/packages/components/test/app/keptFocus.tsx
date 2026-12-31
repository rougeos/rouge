// What is switched off while it has the keyboard (test/kept_focus.py, T1886): a dialog that switches
// off what a person could be on, as a form does while it sends, each followed by a button that stays
// enabled; an element of the app's own that hears every press; two inside a box that is switched off
// around them; a button that switches itself off by its own press; and all that the app hears.
import { useEffect, useLayoutEffect, useRef, useState, type FC } from "react";
import { addFieldListener, addKeyListener, instantly, native, render, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Dialog, Row, SegmentedControl, Select, Slider, Switch, TextArea, TextInput } from "../../src/index.ts";

//
// Constants.
//

const OPTIONS = [{ value: "a", label: "Alpha" }, { value: "b", label: "Beta" }];

// How often the app has something of its own to say, from Control+T to the next.
const LATER_MS = 2000;

// How long the app is busy after it switched everything off in answer to Return in the field.
const BUSY_MS = 600;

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
  items-center
  gap-4
`;

const Place = tiwi.view`
  w-8
  h-4
`;

// An app's own, with a look for a hover and a press: nothing of it shows while it is switched off.
const Raw = tiwi.view`
  w-16
  h-6
  bg-fill-2
  hover:bg-danger
  active:bg-danger
  focus-visible:ring-2
  ring-focus-ring
  disabled:opacity-disabled
`;

const Readouts = tiwi(Row)`
  flex-wrap
  gap-2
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
  const [isOpen, setIsOpen] = useState(true);
  const [isOff, setIsOff] = useState(false);
  const [isSent, setIsSent] = useState(false);
  const [isSentAway, setIsSentAway] = useState(false);
  const [field, setField] = useState("");
  const [area, setArea] = useState("");
  const [heard, setHeard] = useState<readonly string[]>([]);
  const [isTelling, setIsTelling] = useState(false);
  const other = useRef<HostNode>(null);
  // Does an edit in the field that has the keyboard, as an app's Edit menu does.
  const edit = useRef<(what: "paste" | "undo") => void>(undefined);
  useEffect(() => addFieldListener(told => { edit.current = told?.edit; }), []);

  const hear = (what: string) => setHeard(before => [...before, what]);
  useEffect(() => addKeyListener(e => {
    if (e.cmd && e.key === "d") return setIsOff(before => !before);
    if (e.cmd && e.key === "o") return setIsOpen(true);
    // Switched off, and the keyboard put elsewhere, by one change of the app's.
    if (e.cmd && e.key === "h") {
      setIsOff(true);
      return setIsSentAway(true);
    }
    if (e.cmd && e.key === "g") {
      if (other.current) native.focus(other.current);
      return;
    }
    if (e.cmd && e.key === "f") return setHeard([]);
    // An edit asked for, and the field switched off in the same batch of the app's.
    if (e.cmd && (e.key === "j" || e.key === "l")) {
      edit.current?.(e.key === "j" ? "paste" : "undo");
      return instantly(() => setIsOff(true));
    }
    if (e.cmd && e.key === "t") return setIsTelling(before => !before);
    if (e.cmd && e.key === "i") {
      setField("");
      setArea("");
      return;
    }
    hear(`window:${e.cmd ? "cmd+" : ""}${e.key}`);
  }), []);

  useEffect(() => {
    if (!isTelling) return;
    const timer = setInterval(() => hear("later"), LATER_MS);
    return () => clearInterval(timer);
  }, [isTelling]);

  useLayoutEffect(() => {
    if (isSentAway && other.current) native.focus(other.current);
    setIsSentAway(false);
  }, [isSentAway]);

  const close = (how: string) => {
    hear(how);
    setIsOpen(false);
    setIsOff(false);
    setIsSent(false);
  };
  const sendField = () => {
    hear("submit");
    setIsOff(true);
    setTimeout(() => {
      const until = Date.now() + BUSY_MS;
      while (Date.now() < until);
    }, 0);
  };

  // Inside the dialog while it is open: nothing behind it can be read.
  const readouts = (
    <Readouts>
        <Out id="open" value={isOpen ? "yes" : "no"} />
        <Out id="off" value={isOff ? "yes" : "no"} />
        <Out id="sent" value={isSent ? "yes" : "no"} />
        <Out id="field" value={field || "empty"} />
        <Out id="area" value={area || "empty"} />
        <Out id="heard" value={heard.join(",") || "nothing"} />
    </Readouts>
  );

  return (
    <Page>
      {isOpen ? undefined : readouts}
      {isOpen ? (
        <Dialog title="Send" testID="dialog" isWide onConfirm={() => hear("confirm")} onCancel={() => close("cancel")}>
          {readouts}
          <TextInput testID="field" label="Field" value={field} isDisabled={isOff} onChange={setField} onSubmit={sendField} />
          <Button testID="after-field">After field</Button>
          {/* Where the page puts the keyboard itself. */}
          <Place ref={other} focusable testID="place" role="button" aria-label="Place" />
          <TextArea testID="area" label="Area" value={area} isDisabled={isOff} onChange={setArea} />
          <Line>
            <Button testID="after-area">After area</Button>
            <Button testID="button" isDisabled={isOff} onPress={() => hear("press:button")}>Button</Button>
            <Button testID="after-button">After button</Button>
          </Line>
          <Line>
            <Switch testID="switch" label="Switch" isDisabled={isOff} onChange={() => hear("press:switch")} />
            <Button testID="after-switch">After switch</Button>
            <Select testID="select" label="Select" defaultValue="a" options={OPTIONS} isDisabled={isOff} onChange={v => hear(`select:${v}`)} />
            <Button testID="after-select">After select</Button>
          </Line>
          <Line>
            <SegmentedControl testID="segments" label="Segments" defaultValue="a" options={OPTIONS} isDisabled={isOff} onChange={v => hear(`segment:${v}`)} />
            <Button testID="after-segments">After segments</Button>
          </Line>
          <Slider testID="slider" label="Slider" defaultValue={0.5} step={0.1} isDisabled={isOff} onChange={() => hear("slider")} />
          <Button testID="after-slider">After slider</Button>
          <Line>
            <Raw
              testID="raw" focusable role="button" aria-label="Raw" disabled={isOff}
              onPress={() => hear("press:raw")} onDoublePress={() => hear("double:raw")}
              onLongPress={() => hear("long:raw")} onContextMenu={() => hear("context:raw")}
            />
            <Button testID="after-raw">After raw</Button>
          </Line>
          <Line disabled={isOff}>
            <Raw testID="in-a" focusable role="button" aria-label="In A" onPress={() => hear("press:in-a")} />
            <Raw testID="in-b" focusable role="button" aria-label="In B" onPress={() => hear("press:in-b")} />
          </Line>
          <Button testID="after-box">After box</Button>
          <Button testID="send" isDisabled={isSent} onPress={() => { hear("press:send"); setIsSent(true); }}>Send</Button>
          <Button testID="after-send">After send</Button>
        </Dialog>
      ) : undefined}
    </Page>
  );
};

render(<App />);
