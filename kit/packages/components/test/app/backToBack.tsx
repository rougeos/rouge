// Two presses back to back (test/back_to_back.py; T440, T444): the first enables the control the
// second lands on, as the screen corners prototype's corner enables its top bar. The bar is
// disabled while the corner is square. The answer control makes the app answer a new corner at
// once, or after 150 ms of work on its thread, so that the time between a press and the app's
// answer is long enough to be met every time. The slow field's change handler works for 30 ms
// before it answers (150 ms with the answer control on "After 150 ms"), for typing against a
// slow app (test/held_typing.py; T444); a text that ends with "!" stalls the app for 1.6 s,
// past the busy limit. The slow
// slider's works for 12 ms a change, longer than a mouse's motion takes to come, for a drag
// whose every motion sends the app an event (test/held_drag.py; T444), and in the slow answer
// mode it stalls the app for 1.6 s, once, as it passes the middle; its readout gives the
// changes of the last drag, the largest step between two, in thousandths of its range, and its
// value. The stall box makes the app work for 900 ms, under the busy limit; the tap box counts
// single presses and the second presses of double presses (test/held_typing.py, `double`); the
// views box shows how many times the window's view has been built (held-wait-sleeps).
import { useRef, useState, type FC } from "react";
import { native, render, type PressEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { SegmentedControl, Slider, TextInput } from "../../src/index.ts";

//
// Constants.
//

type Corner = "square" | "round" | "rounder";
type Bar = "a" | "b" | "c";
type Answer = "fast" | "slow";

const CORNERS: { value: Corner; label: string }[] = [
  { value: "square", label: "Square" },
  { value: "round", label: "Round" },
  { value: "rounder", label: "Rounder" },
];

const BARS: { value: Bar; label: string }[] = [
  { value: "a", label: "A" },
  { value: "b", label: "B" },
  { value: "c", label: "C" },
];

const ANSWERS: { value: Answer; label: string }[] = [
  { value: "fast", label: "At once" },
  { value: "slow", label: "After 150 ms" },
];

const SLOW_MS = 150;
const SLOW_FIELD_MS = 30;
const SLOW_SLIDER_MS = 12;
const STALL_MS = 1600;
// Past the busy limit and the 10 s of type-ahead after it (held_typing.py, `key-past-limit`).
const LONG_STALL_MS = 13000;
const SHORT_STALL_MS = 900;

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  items-start
  gap-4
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

//
// Component.
//

const App: FC = () => {
  const [corner, setCorner] = useState<Corner>("square");
  const [bar, setBar] = useState<Bar>("a");
  const [answer, setAnswer] = useState<Answer>("fast");
  const [text, setText] = useState("");
  const [slide, setSlide] = useState({ value: 0, changes: 0, step: 0, isEnded: true });
  const onCorner = (v: Corner) => {
    const until = performance.now() + (answer === "slow" ? SLOW_MS : 0);
    while (performance.now() < until) {
      // The app's work before it answers.
    }
    setCorner(v);
  };
  const onText = (v: string) => {
    const until =
      performance.now() + (v.endsWith("#") ? LONG_STALL_MS : v.endsWith("!") ? STALL_MS : answer === "slow" ? SLOW_MS : SLOW_FIELD_MS);
    while (performance.now() < until) {
      // The app's work before it answers a change.
    }
    setText(v);
  };
  const stalledOnce = useRef(false);
  const onSlide = (v: number) => {
    // With the answer control on "After 150 ms", the first change past the middle stalls the
    // app past the busy limit, once (test/held_drag.py, `release-in-stall`).
    const stall = answer === "slow" && v >= 0.5 && !stalledOnce.current;
    if (stall) {
      stalledOnce.current = true;
    }
    const until = performance.now() + (stall ? STALL_MS : SLOW_SLIDER_MS);
    while (performance.now() < until) {
      // The app's work before it answers a change.
    }
    // A drag's first change (the press) is where the pointer went down, not a step.
    setSlide(s => s.isEnded
      ? { value: v, changes: 1, step: 0, isEnded: false }
      : { value: v, changes: s.changes + 1, step: Math.max(s.step, Math.round(Math.abs(v - s.value) * 1000)), isEnded: false });
  };
  const [taps, setTaps] = useState({ singles: 0, doubles: 0 });
  const onStall = () => {
    const until = performance.now() + SHORT_STALL_MS;
    while (performance.now() < until) {
      // The app stuck, under the busy limit.
    }
  };
  const onTap = (e: PressEvent) => setTaps(t => e.count === 2 ? { ...t, doubles: t.doubles + 1 } : { ...t, singles: t.singles + 1 });
  const tapsOut = `b2b-taps=${taps.singles} ${taps.doubles}`;
  const onSlideEnd = () => setSlide(s => ({ ...s, isEnded: true }));
  const [views, setViews] = useState(-1);
  const onViews = () => setViews(native.stats().views ?? -1);
  const viewsOut = `b2b-views=${views}`;
  const readout = `b2b-slide=${slide.changes} ${slide.step} ${Math.round(slide.value * 1000)}`;
  return (
    <Page>
      <SegmentedControl label="Corner" options={CORNERS} value={corner} onChange={onCorner} testID="b2b-corner" />
      <SegmentedControl label="Bar" options={BARS} value={bar} onChange={setBar} isDisabled={corner === "square"} testID="b2b-bar" />
      <SegmentedControl label="Answer" options={ANSWERS} value={answer} onChange={setAnswer} testID="b2b-answer" />
      <TextInput label="Slow field" value={text} onChange={onText} spelling="off" testID="b2b-slow-field" />
      <Slider label="Slow slider" value={slide.value} onChange={onSlide} onChangeEnd={onSlideEnd} testID="b2b-slider" />
      <Readout testID="b2b-slide" role="status" aria-label={readout}>{readout}</Readout>
      <Box testID="b2b-stall" role="button" aria-label="Stall" onPress={onStall} />
      <Box testID="b2b-tap" role="button" aria-label="Tap" onPress={onTap} />
      <Readout testID="b2b-taps" role="status" aria-label={tapsOut}>{tapsOut}</Readout>
      <Box testID="b2b-views-box" role="button" aria-label="Views" onPress={onViews} />
      <Readout testID="b2b-views" role="status" aria-label={viewsOut}>{viewsOut}</Readout>
    </Page>
  );
};

render(<App />);
