// The motion tokens (kit/design/tokens.md, "Motion"). Each entry plays by itself: a timer in the
// entry changes its state every couple of seconds, and the classes decide what moves, as in an
// app. Replay (or Space) starts the cycle again from rest; Pause holds it.
import { entry, isSnapshot } from "@rouge-kit/canvas";
import { addKeyListener, instantly } from "@rouge-kit/react";
import { useCallback, useEffect, useState, type ReactNode } from "react";

/**
 * A state that flips every `ms` while playing: the entry's motion runs from an ordinary state
 * change made by a timer. `replay` lands back at rest at once, then plays again.
 */
function useCycle(ms: number) {
  // A snapshot holds still, in the "on" state, so it shows the popup, the inserted row and the
  // moved dots.
  const [on, setOn] = useState(isSnapshot());
  const [playing, setPlaying] = useState(!isSnapshot());
  const [run, setRun] = useState(0);
  useEffect(() => {
    if (!playing) return;
    const first = setTimeout(() => setOn(true), 300);
    const t = setInterval(() => setOn((v) => !v), ms);
    return () => { clearTimeout(first); clearInterval(t); };
  }, [playing, ms, run]);
  const replay = useCallback(() => {
    instantly(() => setOn(false));
    setPlaying(true);
    setRun((n) => n + 1);
  }, []);
  useEffect(() => addKeyListener((k) => { if (k.key === " ") replay(); }), [replay]);
  return { on, playing, replay, pause: () => setPlaying((p) => !p) };
}

function Controls({ cycle, note }: { cycle: ReturnType<typeof useCycle>; note?: string }) {
  return (
    <view className="flex flex-row items-center gap-2 mb-2">
      <view testID="motion-replay" role="button" aria-label="Replay" onPress={cycle.replay}
        className="flex items-center justify-center h-[26px] px-3 rounded-lg bg-fill-2 active:bg-fill-4">
        <text className="text-xs text-primary">Replay</text>
      </view>
      <view testID="motion-pause" role="button" aria-label={cycle.playing ? "Pause" : "Play"} onPress={cycle.pause}
        className="flex items-center justify-center h-[26px] px-3 rounded-lg bg-fill-2 active:bg-fill-4">
        <text className="text-xs text-primary">{cycle.playing ? "Pause" : "Play"}</text>
      </view>
      {note && <text className="text-xs text-tertiary">{note}</text>}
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

// Each spacer is written out with its own classes so the compiler sees every one. The dot is
// pushed by a spacer whose width changes, which the renderer animates as layout.
export const Durations = entry("Durations and curves", () => {
  const cycle = useCycle(1600);
  const on = cycle.on;
  return (
    <view className="flex flex-col gap-2">
      <Controls cycle={cycle} />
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
  const cycle = useCycle(1800);
  const w = cycle.on ? 296 : 0;
  const on = cycle.on;
  return (
    <view className="flex flex-col gap-2">
      <Controls cycle={cycle} />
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

// A popup that fades and scales in, and fades out: `enter-scale exit-fade` with no motion of its
// own plays on the default enter and exit curves (150 ms ease-out in, 120 ms ease-in out).
export const Popup = entry("Popup in and out", () => {
  const cycle = useCycle(1400);
  return (
    <view className="flex flex-col gap-2">
      <Controls cycle={cycle} note="enter-scale exit-fade · 150 ms in, 120 ms out" />
      <view className="flex flex-col items-start h-40 w-72">
        <view className="flex items-center h-7 px-3 rounded-lg bg-fill-2">
          <text className="text-xs text-primary">Options ▾</text>
        </view>
        {cycle.on && (
          <view testID="motion-popup" className="flex flex-col w-48 mt-1 p-1 rounded-lg bg-surface-1 shadow-floating enter-scale exit-fade">
            {["Rename", "Duplicate", "Move to…", "Delete"].map((t) => (
              <view key={t} className="flex items-center h-7 px-2 rounded-md">
                <text className="text-xs text-primary">{t}</text>
              </view>
            ))}
          </view>
        )}
      </view>
    </view>
  );
}, { group: "Design/Motion", size: [420, 280], center: true });

// Layout animation: a row inserted at the top pushes the others down and a removed one lets
// them close up (`layout` on each row, `enter-fade exit-fade`); a panel changes size on a spring.
export const Layout = entry("Layout", () => {
  const cycle = useCycle(1600);
  const rows = cycle.on ? ["New message", "Design review", "Lunch", "Weekly sync"] : ["Design review", "Lunch", "Weekly sync"];
  return (
    <view className="flex flex-col gap-2">
      <Controls cycle={cycle} note="layout rows · spring-snappy panel" />
      <view className="flex flex-row items-start gap-6">
        <view className="flex flex-col gap-1 w-48">
          {rows.map((r) => (
            <view key={r} testID={`motion-row-${r}`} layout className="flex items-center h-7 px-2 rounded-md bg-fill-1 enter-fade exit-fade">
              <text className="text-xs text-primary">{r}</text>
            </view>
          ))}
        </view>
        <view testID="motion-panel" className={cycle.on ? "w-56 h-32 rounded-xl bg-fill-2 spring-snappy" : "w-28 h-20 rounded-xl bg-fill-2 spring-snappy"} />
      </view>
    </view>
  );
}, { group: "Design/Motion", size: [560, 280], center: true });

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
