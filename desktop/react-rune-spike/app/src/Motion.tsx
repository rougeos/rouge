import { useState } from "react";
import { Button, Card } from "./ui";
import { cn } from "./cn";

const CHIP = ["bg-rose-400", "bg-amber-400", "bg-emerald-400", "bg-sky-400", "bg-violet-400"];

/** Blocks the JavaScript thread: animation must keep running (it lives in Rust). */
function blockJs(ms: number) {
  const end = Date.now() + ms;
  while (Date.now() < end) { /* busy */ }
}

export function Motion() {
  const [wide, setWide] = useState(false);
  const [order, setOrder] = useState([1, 2, 3, 4, 5]);
  const [toasts, setToasts] = useState<number[]>([]);
  const [second, setSecond] = useState(false);
  const [expanded, setExpanded] = useState(false);
  return (
    <view className="flex gap-4 grow min-h-0">
      <view className="flex flex-col gap-4">
        <Card title="SPRING AND LAYOUT">
          <view className="flex items-center gap-3">
            <Button testID="toggle-spring" label="Spring" onPress={() => setWide((w) => !w)} />
            <view testID="pill" className={cn("h-9 rounded-full bg-accent spring-bouncy", wide ? "w-64" : "w-24")} />
          </view>
          <view className="flex items-center gap-3">
            <Button testID="shuffle" label="Shuffle" onPress={() => setOrder((o) => [...o.slice(2), ...o.slice(0, 2)])} />
            <view className="flex gap-2">
              {order.map((n) => (
                <view key={n} testID={`chip-${n}`} layout className={cn("flex items-center justify-center size-11 rounded-xl", CHIP[n - 1])}>
                  <text className="text-lg font-semibold text-white">{String(n)}</text>
                </view>
              ))}
            </view>
          </view>
        </Card>
        <Card title="ENTER AND EXIT">
          <view className="flex gap-2">
            <Button testID="toast-add" label="Add" onPress={() => setToasts((t) => [...t, Date.now()])} />
            <Button testID="toast-remove" label="Remove" onPress={() => setToasts((t) => t.slice(1))} />
          </view>
          <view className="flex flex-col gap-1.5 w-72">
            {toasts.map((t) => (
              <view key={t} layout className="px-3 py-2 rounded-lg bg-raised enter-scale exit-slide-down">
                <text className="text-sm text-ink">{`Toast ${new Date(t).toISOString().slice(17, 22)}`}</text>
              </view>
            ))}
          </view>
        </Card>
        <Card title="SCREENS AND SHARED ELEMENT">
          <view className="flex items-center gap-3">
            <Button testID="next" label={second ? "Back" : "Next"} onPress={() => setSecond((s) => !s)} />
            <view className="w-64 h-24 rounded-2xl overflow-hidden">
              {second ? (
                <view key="b" testID="screen-b" className="flex flex-col w-64 h-24 p-3 rounded-2xl bg-accent-soft enter-push exit-push">
                  <text className="text-base font-semibold text-ink">Screen B</text>
                  <text className="text-xs text-muted">Back returns to A</text>
                </view>
              ) : (
                <view key="a" testID="screen-a" className="flex flex-col w-64 h-24 p-3 rounded-2xl bg-raised enter-push exit-push">
                  <text className="text-base font-semibold text-ink">Screen A</text>
                  <text className="text-xs text-muted">Press Next to push screen B</text>
                </view>
              )}
            </view>
          </view>
          <view className="flex items-start gap-3">
            <Button testID="expand" label={expanded ? "Collapse" : "Expand"} onPress={() => setExpanded((e) => !e)} />
            {expanded ? (
              <view key="big" matched="hero" testID="hero-big" className="w-64 h-32 rounded-3xl bg-linear-to-br from-sky-400 to-violet-500" />
            ) : (
              <view key="small" matched="hero" testID="hero-small" className="size-12 rounded-xl bg-linear-to-br from-sky-400 to-violet-500" />
            )}
          </view>
        </Card>
      </view>
      <view className="flex flex-col gap-4">
        <Card title="LOOPS AND BACKDROP BLUR">
          <view className="flex items-center gap-4">
            <view testID="spinner" className="size-10 rounded-lg bg-linear-to-r from-accent to-teal-400 animate-spin" />
            <Button testID="block-js" label="Block JS 2 s" onPress={() => blockJs(2000)} />
          </view>
          <view className="w-[420px] h-40 rounded-2xl overflow-hidden bg-surface">
            <view className="absolute left-2 top-4 size-28 rounded-full bg-rose-400 loop-drift" />
            <view className="absolute left-40 top-8 size-28 rounded-full bg-sky-400 loop-drift" />
            <view className="absolute left-72 top-2 size-28 rounded-full bg-amber-300 loop-drift" />
            <view testID="glass" className="absolute left-14 top-12 flex items-center justify-center w-72 h-16 rounded-2xl backdrop-blur-lg bg-white/20 border border-white/40">
              <text className="text-base font-semibold text-white">Backdrop blur</text>
            </view>
          </view>
        </Card>
        <Card title="ON THE UI THREAD (Q74): SCROLL-LINKED AND DRAG">
          <view className="flex gap-4">
            <view className="flex flex-col w-56 h-56 rounded-xl overflow-hidden bg-canvas">
              {/* Header fades and shrinks as the list scrolls: evaluated in Rust each frame. */}
              <view testID="feed-header" className="flex items-center px-3 h-12 bg-accent"
                bind={[{ p: "opacity", src: "feed", i: [0, 120], o: [1, 0.25] }, { p: "scale", src: "feed", i: [0, 120], o: [1, 0.9] }]}>
                <text className="text-sm font-semibold text-white">Scroll me</text>
              </view>
              <scroll testID="feed" scrollValue="feed" className="grow min-h-0">
                {Array.from({ length: 30 }, (_, i) => (
                  <text key={i} className="text-sm text-ink px-3 py-1.5">{`Feed line ${i + 1}`}</text>
                ))}
              </scroll>
            </view>
            <view className="flex flex-col gap-3 items-center w-48">
              {/* Drag sideways: follows the pointer in Rust, springs back on release. */}
              <view testID="drag-card" drag={{ axis: "x", value: "card", spring: [0.55, 0.4] }}
                className="flex items-center justify-center w-36 h-24 rounded-2xl bg-linear-to-br from-rose-400 to-amber-300 shadow-lg">
                <text className="text-sm font-semibold text-white">Drag me</text>
              </view>
              <text testID="drag-label" className="text-xs text-muted" bind={[{ p: "opacity", src: "card", i: [-120, 0], o: [1, 0.2] }]}>
                Left: revealed
              </text>
            </view>
          </view>
        </Card>
      </view>
    </view>
  );
}
