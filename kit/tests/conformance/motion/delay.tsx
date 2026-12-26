// An entrance that starts a set time after its element appears (`enter-delay-*`, T744), and the
// standard entrance and exit by their names (`enter-standard`, `exit-standard`, T1596): the
// fixture of the conformance suite's group `enter-delay` (tests/conformance/run.py). Each button
// shows one case, and hides it when pressed again. `edge` appears with the case, at once: what
// the wait is measured from.
import { HostNode, native, render } from "@rouge-kit/react";
import { useEffect, useRef, useState } from "react";

const CASES = ["delay", "timer", "wait", "scroll", "plain", "blur"] as const;
type Case = (typeof CASES)[number];

/** Keeps the app's thread from answering for 120 ms, as building a heavy panel does. */
function keepBusy() {
  const end = performance.now() + 120;
  while (performance.now() < end);
}

/** The content 40 ms behind the edge while the app is busy: on the renderer's delay, or, to show
 *  that the check can tell, put there by a timer of the app's. */
function Late({ by }: { by: "delay" | "timer" }) {
  const [isIn, setIsIn] = useState(by === "delay");
  useEffect(() => {
    if (by === "timer") setTimeout(() => setIsIn(true), 40);
    // After this commit has been sent, and before the timer above can run.
    setTimeout(keepBusy, 0);
  }, []);
  if (!isIn) return null;
  return by === "delay"
    ? <view testID="late" className="w-20 h-10 bg-blue-500 motion-appear enter-scale exit-scale enter-delay-40" />
    : <view testID="late" className="w-20 h-10 bg-blue-500 motion-appear enter-scale exit-scale" />;
}

/** A wait long enough to look into: the element asks for the focus as it mounts. */
function Waiting() {
  const ref = useRef<HostNode>(null);
  useEffect(() => { if (ref.current) native.focus(ref.current); }, []);
  return <view ref={ref} testID="late" role="button" aria-label="late" onPress={() => {}} className="w-20 h-10 bg-blue-500 motion-appear enter-scale exit-scale enter-delay-600" />;
}

/** A scroll area, which the backend wraps with its scroll bar: the wrapper is what enters. On
 *  Move's 0.4 s, which is far enough from the renderer's own 0.3 s to tell the two apart. */
function Scrolled() {
  return (
    <scroll className="w-20 h-10 motion-move enter-fade enter-delay-200">
      <view testID="late" className="w-20 h-10 bg-blue-500" />
    </scroll>
  );
}

/** The standard entrance and exit by name, without a blur and with one: 40 points at its smaller
 *  side, so a blur by its size is 5. */
function Standard({ blurs }: { blurs: boolean }) {
  return blurs
    ? <view testID="late" className="w-20 h-10 bg-blue-500 enter-standard-blur exit-standard-blur" />
    : <view testID="late" className="w-20 h-10 bg-blue-500 enter-standard exit-standard" />;
}

function Shown({ by }: { by: Case }) {
  switch (by) {
    case "wait": return <Waiting />;
    case "scroll": return <Scrolled />;
    case "plain": return <Standard blurs={false} />;
    case "blur": return <Standard blurs />;
    default: return <Late by={by} />;
  }
}

function App() {
  const [shown, setShown] = useState<Case>();
  return (
    <view className="flex flex-col gap-2 p-3 w-full h-full">
      <view className="flex flex-row gap-2">
        {CASES.map((c) => (
          <view key={c} testID={`show-${c}`} role="button" aria-label={c} onPress={() => setShown((s) => (s === c ? undefined : c))} className="h-6 px-2 rounded bg-gray-200">
            <text className="text-xs">{c}</text>
          </view>
        ))}
      </view>
      {/* The row stays: what is in a parent that goes, goes with it, with no exit of its own. */}
      <view className="flex flex-row gap-2">
        {shown && <view testID="edge" className="w-2 h-10 bg-blue-300" />}
        {shown && <Shown key={shown} by={shown} />}
        {shown && <view testID="next" className="w-2 h-10 bg-blue-300" />}
      </view>
    </view>
  );
}

render(<App />);
