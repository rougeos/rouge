// Keys and clicks typed while the app is sent a stream of events that are not input
// (test/held_stream.py; T444). With the stream on, the app scrolls its own view every 16 ms, so
// the renderer sends it a scroll event each frame, and it works 8 ms on each before it answers,
// as a list that is sent its ranges without pause keeps an app busy; the count of scroll events
// is shown four times a second, not at each, so that the app's own drawing adds little. The field and the tap box
// note when each change and each press reached the app (wall clock, ms), for the check to set
// against when it sent them. The stream box turns the stream on and off.
import { useEffect, useRef, useState, type FC } from "react";
import { native, render, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { TextInput } from "../../src/index.ts";

//
// Constants.
//

const TICK_MS = 16;
const WORK_MS = 8;
const SHOW_MS = 250;
const STEP = 40;

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  items-start
  gap-3
  p-4
  w-full
  h-full
  bg-surface-1
`;

const Readout = tiwi.text`
  text-xs
`;

const Box = tiwi.view`
  w-24
  h-6
  rounded-md
  bg-fill-3
`;

const Scroller = tiwi.scroll`
  w-48
  h-24
`;

const Tall = tiwi.view`
  w-full
  h-[2000px]
  shrink-0
`;

//
// Component.
//

const App: FC = () => {
  const [text, setText] = useState("");
  const [isStreaming, setIsStreaming] = useState(false);
  const [scrolls, setScrolls] = useState(0);
  const scrolled = useRef(0);
  const [keys, setKeys] = useState<number[]>([]);
  const [taps, setTaps] = useState<number[]>([]);
  const scroller = useRef<HostNode>(null);
  useEffect(() => {
    if (!isStreaming) {
      return;
    }
    let y = 0;
    const timer = setInterval(() => {
      y = y === 0 ? STEP : 0;
      if (scroller.current) {
        native.scrollTo(scroller.current, 0, y);
      }
    }, TICK_MS);
    const shown = setInterval(() => setScrolls(scrolled.current), SHOW_MS);
    return () => {
      clearInterval(timer);
      clearInterval(shown);
      setScrolls(scrolled.current);
    };
  }, [isStreaming]);
  const onToggle = () => setIsStreaming(s => !s);
  const onScroll = () => {
    const until = performance.now() + WORK_MS;
    while (performance.now() < until) {
      // The app's work on each event of the stream.
    }
    scrolled.current += 1;
  };
  const onText = (v: string) => {
    const at = Date.now();
    setKeys(k => [...k, at]);
    setText(v);
  };
  const onTap = () => {
    const at = Date.now();
    setTaps(t => [...t, at]);
  };
  const scrollsOut = `stream-scrolls=${scrolls}`;
  const keysOut = `stream-keys=${keys.join(",")}`;
  const tapsOut = `stream-taps=${taps.join(",")}`;
  return (
    <Page>
      <Box testID="stream-toggle" role="button" aria-label="Stream" onPress={onToggle} />
      <TextInput label="Field" value={text} onChange={onText} spelling="off" testID="stream-field" />
      <Box testID="stream-tap" role="button" aria-label="Tap" onPress={onTap} />
      <Readout testID="stream-scrolls" role="status" aria-label={scrollsOut}>{scrollsOut}</Readout>
      <Readout testID="stream-keys" role="status" aria-label={keysOut}>{keysOut}</Readout>
      <Readout testID="stream-taps" role="status" aria-label={tapsOut}>{tapsOut}</Readout>
      <Scroller ref={scroller} testID="stream-scroller" onScroll={onScroll}>
        <Tall />
      </Scroller>
    </Page>
  );
};

render(<App />);
