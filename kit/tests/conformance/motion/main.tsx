// The motion fixture for the conformance suite (tests/conformance/run.py, group `motion`).
// Each button changes state from app code; the checks sample what is drawn frame by frame
// through the inspect interface (`drawn`) and compare it with what the classes ask for.
import { render, TemplateList, VirtualList } from "@rouge-kit/react";
import { useState, type ReactNode } from "react";

function Button({ id, onPress }: { id: string; onPress: () => void }) {
  return (
    <view testID={id} role="button" aria-label={id} onPress={onPress} className="h-6 px-2 rounded bg-gray-200">
      <text className="text-xs">{id}</text>
    </view>
  );
}

function Row({ children }: { children: ReactNode }) {
  return <view className="flex flex-row items-center gap-2 h-8">{children}</view>;
}

const ROWS = Array.from({ length: 2000 }, (_, i) => i);
const RECORDS = ROWS.map((i) => ({ id: i }));

function App() {
  const [wide, setWide] = useState(false);
  const [open, setOpen] = useState(false);
  const [timed, setTimed] = useState(false);
  const [extra, setExtra] = useState(false);
  const [items, setItems] = useState(["a", "b", "c"]);
  const [count, setCount] = useState(0);
  const [panel, setPanel] = useState(false);
  const [records, setRecords] = useState(RECORDS);

  return (
    <view className="flex flex-col gap-1 p-3 w-full h-full">
      <Row>
        <Button id="toggle" onPress={() => setWide((v) => !v)} />
        <Button id="open" onPress={() => setOpen((v) => !v)} />
        <Button id="timer" onPress={() => setTimeout(() => setTimed((v) => !v), 300)} />
        <Button id="add-plain" onPress={() => setExtra((v) => !v)} />
        <Button id="insert" onPress={() => setItems((l) => (l[0] === "new" ? l.slice(1) : ["new", ...l]))} />
        <Button id="count" onPress={() => setCount((c) => c + 1)} />
        <Button id="panel" onPress={() => setPanel((v) => !v)} />
        <Button id="t-insert" onPress={() => setRecords((l) => [{ id: -1 - l.length }, ...l])} />
      </Row>
      {/* A transition class: width on a 300 ms curve. */}
      <Row><view testID="tween" className={wide ? "h-4 w-[240px] bg-blue-500 transition duration-300 ease-out" : "h-4 w-[40px] bg-blue-500 transition duration-300 ease-out"} /><view testID="follower" className="size-4 bg-blue-200" /></Row>
      {/* An overshooting curve, played exactly: 250 ms, 5.3% (10.6 px) past each end at 157 ms. */}
      <Row><view testID="overshoot" className={wide ? "h-4 w-[240px] bg-blue-500 transition duration-250 ease-[cubic-bezier(0.34,1.4,0.64,1)]" : "h-4 w-[40px] bg-blue-500 transition duration-250 ease-[cubic-bezier(0.34,1.4,0.64,1)]"} /></Row>
      {/* A spring class. */}
      <Row><view testID="spring" className={wide ? "h-4 w-[240px] bg-blue-500 spring-bouncy" : "h-4 w-[40px] bg-blue-500 spring-bouncy"} /></Row>
      {/* No motion asked for: lands at once. */}
      <Row><view testID="plain" className={wide ? "h-4 w-[240px] bg-blue-500" : "h-4 w-[40px] bg-blue-500"} /></Row>
      {/* Opacity and scale on a transition. */}
      <Row><view testID="fader" className={wide ? "size-4 bg-blue-500 opacity-20 scale-110 transition duration-300" : "size-4 bg-blue-500 transition duration-300"} /></Row>
      {/* Changed by a timer, not by the press that armed it. */}
      <Row><view testID="timed" className={timed ? "h-4 w-[240px] bg-blue-500 transition duration-300" : "h-4 w-[40px] bg-blue-500 transition duration-300"} /></Row>
      {/* A colour that follows the appearance, on an element with a transition. */}
      <Row><view testID="swatch" className="size-4 bg-swatch transition duration-300" /></Row>
      {/* Enters and exits: a popup that fades and scales, on the default curves. */}
      <Row>{open && <view testID="popup" className="w-20 h-6 rounded bg-blue-500 enter-scale exit-fade" />}</Row>
      {/* An exit on the design's ease-in curve, which only an entrance or an exit can draw. */}
      <Row>{open && <view testID="ease-in-exit" className="w-20 h-6 rounded bg-blue-500 transition duration-200 ease-in exit-fade" />}</Row>
      {/* Pressed controls: a colour change on press, no motion of their own, and the same with a
          transition. Pressing changes app state, as a real control does. Neither may move. */}
      <Row>
        <view testID="press-plain" role="button" aria-label="press-plain" onPress={() => setCount((c) => c + 1)}
          className="h-6 w-24 rounded bg-blue-300 active:bg-blue-700" />
        <view testID="press-transition" role="button" aria-label="press-transition" onPress={() => setCount((c) => c + 1)}
          className="h-6 w-24 rounded bg-blue-300 active:bg-blue-700 transition duration-150 ease-out" />
      </Row>
      {/* Present from the first frame, with an entrance: the app's first render lands at once. */}
      <Row><view testID="at-start" className="w-20 h-4 rounded bg-blue-500 enter-fade" /></Row>
      {/* Added later, with no entrance: appears whole. */}
      <Row>{extra && <view testID="added" className="w-20 h-4 rounded bg-blue-500" />}</Row>
      {/* A list whose rows move when one is inserted above them. */}
      <view className="flex flex-col">
        {items.map((k) => (
          <view key={k} testID={`item-${k}`} layout className="h-5 w-24 bg-blue-200 enter-fade exit-fade">
            <text className="text-xs">{k}</text>
          </view>
        ))}
      </view>
      {/* Text changed by app code. */}
      <Row><text testID="counter" className="text-xs transition duration-300">{`Count ${count}`}</text></Row>
      {/* A panel changing size on a spring. */}
      <Row><view testID="panel-box" className={panel ? "h-6 w-[200px] rounded bg-blue-300 spring-snappy" : "h-6 w-[80px] rounded bg-blue-300 spring-snappy"} /></Row>
      {/* A virtual list and a template list whose rows have an entrance class: neither scrolling
          nor an inserted record plays it (D62). */}
      <view className="flex flex-row gap-2">
        <view className="h-40 w-48">
          <VirtualList testID="vlist" className="h-40" items={ROWS} rowHeight={20} getKey={(i) => i}
            renderRow={(i) => <view testID={`v-${i}`} className="h-5 w-40 bg-blue-100 enter-slide-up exit-fade"><text className="text-xs">{`row ${i}`}</text></view>} />
        </view>
        <view className="h-40 w-48">
          <TemplateList testID="tlist" className="h-40" items={records} keyField="id" rowHeight={20}
            row={(r) => <view testID={`t-${r.id}`} className="h-5 w-40 bg-blue-100 enter-slide-up exit-fade"><text className="text-xs">{`row ${r.id}`}</text></view>} />
        </view>
      </view>
    </view>
  );
}

render(<App />);
