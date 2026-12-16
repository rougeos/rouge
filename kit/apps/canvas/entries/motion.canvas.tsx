// The motion tokens (kit/design/tokens.md, "Motion"): press Play (or Space) and each dot moves
// across, or back, with that duration and curve. The dot is pushed by a spacer whose width
// changes, which the renderer animates as layout.
// Known gap: changes that come from the app's JavaScript land at once today, so these dots jump
// instead of moving; the loops below are animated by the renderer itself and do play
// (kit/apps/canvas/README.md, "Not done").
import { entry } from "@rouge-kit/canvas";
import { addKeyListener } from "@rouge-kit/react";
import { useEffect, useState, type ReactNode } from "react";

function Play({ on, onToggle }: { on: boolean; onToggle: () => void }) {
  return (
    <view testID="motion-play" role="button" aria-label="Play" onPress={onToggle}
      className="flex items-center justify-center self-start h-[26px] px-3 rounded-lg bg-fill-2 active:bg-fill-4 mb-2">
      <text className="text-xs text-primary">{on ? "Play back" : "Play"}</text>
    </view>
  );
}

function Track({ label, note, children }: { label: string; note: string; children: ReactNode }) {
  return (
    <view className="flex flex-row items-center gap-4 h-10">
      <view className="flex flex-col w-44">
        <text className="text-xs text-primary">{label}</text>
        <text className="text-xs text-tertiary">{note}</text>
      </view>
      <view className="flex flex-row items-center w-80 h-6 px-1 rounded-full bg-fill-1">{children}</view>
    </view>
  );
}

const Dot = () => <view className="size-4 rounded-full bg-accent" />;

// Each spacer is written out with its own classes so the compiler sees every one.
export const Durations = entry("Durations and curves", () => {
  const [on, setOn] = useState(false);
  useEffect(() => addKeyListener((k) => { if (k.key === " ") setOn((v) => !v); }), []);
  return (
    <view className="flex flex-col gap-2">
      <Play on={on} onToggle={() => setOn((v) => !v)} />
      <Track label="hover · 100 ms" note="ease">
        <view className={on ? "h-4 w-[296px] transition duration-100 ease-in-out" : "h-4 w-0 transition duration-100 ease-in-out"} /><Dot />
      </Track>
      {/* The design's exit curve is ease-in, which the compiler rejects today (a transition settles
          like a spring and cannot end at speed), so this row uses ease-out until exit curves exist. */}
      <Track label="exit · 120 ms" note="ease-out for now">
        <view className={on ? "h-4 w-[296px] transition duration-120 ease-out" : "h-4 w-0 transition duration-120 ease-out"} /><Dot />
      </Track>
      <Track label="scrim · 140 ms" note="ease-out">
        <view className={on ? "h-4 w-[296px] transition duration-140 ease-out" : "h-4 w-0 transition duration-140 ease-out"} /><Dot />
      </Track>
      <Track label="enter · 150 ms" note="ease-out">
        <view className={on ? "h-4 w-[296px] transition duration-150 ease-out" : "h-4 w-0 transition duration-150 ease-out"} /><Dot />
      </Track>
      <Track label="toggle · 250 ms" note="overshoot">
        <view className={on ? "h-4 w-[296px] transition duration-250 ease-overshoot" : "h-4 w-0 transition duration-250 ease-overshoot"} /><Dot />
      </Track>
      <Track label="morph · 300 ms" note="ease-morph">
        <view className={on ? "h-4 w-[296px] transition duration-300 ease-morph" : "h-4 w-0 transition duration-300 ease-morph"} /><Dot />
      </Track>
      <text className="text-xs text-tertiary mt-2">Curves are drawn as springs today; an overshoot curve loses its bounce (kit/design/gaps.md).</text>
    </view>
  );
}, { group: "Design/Motion", size: [640, 400], center: true });

export const Springs = entry("Springs", () => {
  const [on, setOn] = useState(false);
  useEffect(() => addKeyListener((k) => { if (k.key === " ") setOn((v) => !v); }), []);
  const w = on ? 296 : 0;
  return (
    <view className="flex flex-col gap-2">
      <Play on={on} onToggle={() => setOn((v) => !v)} />
      <Track label="spring-expand" note="0.35 s, bounce 0.25">
        <view spring={[0.35, 0.25]} style={{ w, h: 16 }} /><Dot />
      </Track>
      <Track label="spring-settle" note="0.35 s, bounce 0.15">
        <view spring={[0.35, 0.15]} style={{ w, h: 16 }} /><Dot />
      </Track>
      <Track label="spring-toggle" note="0.25 s, bounce 0.3">
        <view spring={[0.25, 0.3]} style={{ w, h: 16 }} /><Dot />
      </Track>
      <Track label="spring-snappy" note="utility: 0.3 s, 0.1">
        <view className={on ? "h-4 w-[296px] spring-snappy" : "h-4 w-0 spring-snappy"} /><Dot />
      </Track>
      <Track label="spring-bouncy" note="utility: 0.55 s, 0.45">
        <view className={on ? "h-4 w-[296px] spring-bouncy" : "h-4 w-0 spring-bouncy"} /><Dot />
      </Track>
    </view>
  );
}, { group: "Design/Motion", size: [640, 360], center: true });

export const Loops = entry("Loops", () => (
  <view className="flex flex-row items-center gap-10">
    <view className="flex flex-col items-center gap-2">
      <view className="size-6 rounded-full border-2 border-line-2 animate-spin">
        <view className="size-2 rounded-full bg-accent" />
      </view>
      <text className="text-xs text-secondary">spinner · 1 s</text>
    </view>
    <view className="flex flex-col items-center gap-2">
      <view className="h-6 w-16 rounded-md bg-fill-3 loop-pulse" />
      <text className="text-xs text-secondary">pulse</text>
    </view>
  </view>
), { group: "Design/Motion", size: "popup" });
