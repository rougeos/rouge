// Travel with Reduce Motion (T1724), and the setting as an app is told it: the fixture of the
// behaviour part `motion-reduced` (../motion_reduced.py). Each button makes one change.
import { render, useIsMotionReduced } from "@rouge-kit/react";
import { useEffect, useState, type ReactNode } from "react";

function Button({ id, onPress }: { id: string; onPress: () => void }): ReactNode {
  return (
    <view testID={id} role="button" aria-label={id} onPress={onPress} className="h-6 px-2 rounded bg-gray-200">
      <text className="text-xs">{id}</text>
    </view>
  );
}

/** A bar out of sight above, or just inside: the task's smallest example. */
function bar(isDown: boolean, more: string): string {
  return `absolute left-0 w-24 h-7 bg-blue-500 ${more} ${isDown ? "top-0" : "-top-7"}`;
}

function App() {
  const isReduced = useIsMotionReduced();
  const [isDown, setIsDown] = useState(false);
  const [isFar, setIsFar] = useState(false);
  const [step, setStep] = useState<number>();
  const [entering, setEntering] = useState<"no" | "new" | "moved">("no");

  // A place that changes at every frame for half a second.
  useEffect(() => {
    if (step === undefined || step >= 30) return;
    const timer = setTimeout(() => setStep(step + 1), 16);
    return () => clearTimeout(timer);
  }, [step]);
  // Moved while its entrance is under way.
  useEffect(() => {
    if (entering !== "new") return;
    const timer = setTimeout(() => setEntering("moved"), 30);
    return () => clearTimeout(timer);
  }, [entering]);

  return (
    <view className="flex flex-col gap-2 p-3 w-full h-full">
      <text testID="told" className="text-xs">{isReduced ? "told: reduced" : "told: full"}</text>
      <view className="flex flex-row gap-2">
        <Button id="move" onPress={() => setIsDown((d) => !d)} />
        <Button id="far" onPress={() => setIsFar((f) => !f)} />
        <Button id="sweep" onPress={() => setStep(0)} />
        <Button id="enter" onPress={() => setEntering((e) => (e === "no" ? "new" : "no"))} />
      </view>
      <view className="relative h-7">
        <view testID="bar" className={bar(isDown, "motion-move")} />
      </view>
      <view className="relative h-7">
        <view testID="faded" className={bar(isDown, "motion-move opacity-50")} />
      </view>
      <view className="relative h-7">
        <view testID="still" className={bar(isDown, "motion-state")} />
      </view>
      <view className="relative h-7">
        <view testID="far-bar" className={`absolute top-0 w-7 h-7 bg-blue-500 motion-move ${isFar ? "left-80" : "left-0"}`} />
      </view>
      <view className="relative h-7">
        <view testID="swept" className="absolute top-0 w-7 h-7 bg-blue-500 motion-move" style={{ abs: [(step ?? 0) * 8, 0, null, null] }} />
      </view>
      <view className="relative h-7">
        {entering !== "no" && (
          <view testID="late" className={`absolute top-0 w-7 h-7 bg-blue-500 motion-move enter-fade ${entering === "moved" ? "left-40" : "left-0"}`} />
        )}
      </view>
      <view testID="drag" role="button" aria-label="drag" drag={{ axis: "x" }} className="w-16 h-7 rounded bg-blue-300 motion-move" />
    </view>
  );
}

render(<App />);
