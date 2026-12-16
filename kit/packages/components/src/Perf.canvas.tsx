// Performance sanity: 500 buttons and 500 switches, against the same count of plain boxes.
// test/perf.mjs mounts both and reports mount time and memory.
import { entry } from "@rouge-kit/canvas";
import { Button } from "./Button.tsx";
import { Switch } from "./toggles.tsx";

const N = 500;
const ids = Array.from({ length: N }, (_, i) => i);

export const ManyControls = entry("500 buttons and 500 switches", () => (
  <view className="flex flex-row flex-wrap gap-1" testID="perf-controls">
    {ids.map((i) => <Button key={`b${i}`} size="compact">{`Item ${i}`}</Button>)}
    {ids.map((i) => <Switch key={`s${i}`} label={`Setting ${i}`} defaultChecked={i % 2 === 0} />)}
  </view>
), { group: "Components/Performance", size: "1920x1080" });

export const ManyBoxes = entry("1000 plain boxes", () => (
  <view className="flex flex-row flex-wrap gap-1" testID="perf-boxes">
    {ids.map((i) => <view key={`b${i}`} className="h-6 px-1.5 rounded-lg bg-fill-2"><text className="text-sm">{`Item ${i}`}</text></view>)}
    {ids.map((i) => <view key={`s${i}`} className="w-[38px] h-5 rounded-full bg-fill-4" />)}
  </view>
), { group: "Components/Performance", size: "1920x1080" });
