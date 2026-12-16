import { useLayoutEffect, useRef, useState, type PointerEvent } from "react";
import { flushSync } from "react-dom";
import { Button, Card, cn } from "./ui";

const CHIP = ["bg-rose-400", "bg-amber-400", "bg-emerald-400", "bg-sky-400", "bg-violet-400"];
const SPRING = "linear(0, 0.2 6%, 0.65 14%, 1.05 24%, 1.17 32%, 1.12 40%, 1.0 50%, 0.96 58%, 0.99 70%, 1.01 82%, 1)";

/** Blocks the main thread: compositor-thread animations keep running, main-thread ones stop. */
function blockJs(ms: number) {
  const end = Date.now() + ms;
  while (Date.now() < end) { /* busy */ }
}

/** Changes state inside a view transition when the engine has them (shared-element and screen push). */
function transition(update: () => void) {
  const d = document as any;
  if (d.startViewTransition) d.startViewTransition(() => flushSync(update));
  else update();
}

/** Layout animation (FLIP) for a keyed row of children, with the Web Animations API. */
function useFlip(deps: unknown[]) {
  const ref = useRef<HTMLDivElement>(null);
  const last = useRef(new Map<string, DOMRect>());
  useLayoutEffect(() => {
    const el = ref.current;
    if (!el) return;
    const now = new Map<string, DOMRect>();
    for (const c of Array.from(el.children) as HTMLElement[]) {
      const k = c.dataset.key!;
      const r = c.getBoundingClientRect();
      now.set(k, r);
      const p = last.current.get(k);
      if (p && (p.left !== r.left || p.top !== r.top)) {
        c.animate([{ transform: `translate(${p.left - r.left}px, ${p.top - r.top}px)` }, { transform: "none" }], { duration: 600, easing: SPRING });
      }
    }
    last.current = now;
  }, deps);
  return ref;
}

function Toasts() {
  const [toasts, setToasts] = useState<{ t: number; leaving?: boolean }[]>([]);
  const remove = () => {
    const first = toasts.find((x) => !x.leaving);
    if (!first) return;
    setToasts((ts) => ts.map((x) => (x === first ? { ...x, leaving: true } : x)));
    setTimeout(() => setToasts((ts) => ts.filter((x) => x.t !== first.t)), 220);
  };
  return (
    <Card title="ENTER AND EXIT">
      <div className="flex gap-2">
        <Button testID="toast-add" label="Add" onPress={() => setToasts((t) => [...t, { t: Date.now() }])} />
        <Button testID="toast-remove" label="Remove" onPress={remove} />
      </div>
      <div className="flex flex-col gap-1.5 w-72">
        {toasts.map(({ t, leaving }) => (
          <div key={t} className={cn("px-3 py-2 rounded-lg bg-raised text-sm text-ink", leaving ? "exit-slide-down" : "enter-scale")}>
            {`Toast ${new Date(t).toISOString().slice(17, 22)}`}
          </div>
        ))}
      </div>
    </Card>
  );
}

function Drag() {
  const ref = useRef<HTMLDivElement>(null);
  const start = useRef<number | null>(null);
  const [dx, setDx] = useState(0);
  const down = (e: PointerEvent) => { start.current = e.clientX - dx; ref.current!.setPointerCapture(e.pointerId); };
  const move = (e: PointerEvent) => { if (start.current !== null) setDx(Math.max(-140, Math.min(140, e.clientX - start.current))); };
  const up = () => {
    start.current = null;
    ref.current!.animate([{ transform: `translateX(${dx}px)` }, { transform: "translateX(0)" }], { duration: 600, easing: SPRING });
    setDx(0);
  };
  return (
    <div className="flex flex-col gap-3 items-center w-48">
      <div ref={ref} data-testid="drag-card" onPointerDown={down} onPointerMove={move} onPointerUp={up} style={{ transform: `translateX(${dx}px)`, touchAction: "none" }}
        className="flex items-center justify-center w-36 h-24 rounded-2xl bg-linear-to-br from-rose-400 to-amber-300 shadow-lg select-none cursor-grab">
        <span className="text-sm font-semibold text-white">Drag me</span>
      </div>
      <span className="text-xs text-muted" style={{ opacity: 0.2 + Math.min(1, Math.max(0, -dx / 120)) * 0.8 }}>Left: revealed</span>
    </div>
  );
}

export function Motion() {
  const [wide, setWide] = useState(false);
  const [order, setOrder] = useState([1, 2, 3, 4, 5]);
  const [second, setSecond] = useState(false);
  const [expanded, setExpanded] = useState(false);
  const chips = useFlip([order]);
  return (
    <div className="flex gap-4 grow min-h-0">
      <div className="flex flex-col gap-4">
        <Card title="SPRING AND LAYOUT">
          <div className="flex items-center gap-3">
            <Button testID="toggle-spring" label="Spring" onPress={() => setWide((w) => !w)} />
            <div data-testid="pill" className={cn("h-9 rounded-full bg-accent spring-bouncy", wide ? "w-64" : "w-24")} />
          </div>
          <div className="flex items-center gap-3">
            <Button testID="shuffle" label="Shuffle" onPress={() => setOrder((o) => [...o.slice(2), ...o.slice(0, 2)])} />
            <div ref={chips} className="flex gap-2">
              {order.map((n) => (
                <div key={n} data-key={n} className={cn("flex items-center justify-center size-11 rounded-xl text-lg font-semibold text-white", CHIP[n - 1])}>{n}</div>
              ))}
            </div>
          </div>
        </Card>
        <Toasts />
        <Card title="SCREENS AND SHARED ELEMENT">
          <div className="flex items-center gap-3">
            <Button testID="next" label={second ? "Back" : "Next"} onPress={() => transition(() => setSecond((s) => !s))} />
            <div className="w-64 h-24 rounded-2xl overflow-hidden">
              <div key={second ? "b" : "a"} className={cn("screen-ab flex flex-col w-64 h-24 p-3 rounded-2xl", second ? "bg-accent-soft" : "bg-raised")}>
                <span className="text-base font-semibold text-ink">{second ? "Screen B" : "Screen A"}</span>
                <span className="text-xs text-muted">{second ? "Back returns to A" : "Press Next to push screen B"}</span>
              </div>
            </div>
          </div>
          <div className="flex items-start gap-3">
            <Button testID="expand" label={expanded ? "Collapse" : "Expand"} onPress={() => transition(() => setExpanded((e) => !e))} />
            <div className={cn("hero bg-linear-to-br from-sky-400 to-violet-500", expanded ? "w-64 h-32 rounded-3xl" : "size-12 rounded-xl")} />
          </div>
        </Card>
      </div>
      <div className="flex flex-col gap-4">
        <Card title="LOOPS AND BACKDROP BLUR">
          <div className="flex items-center gap-4">
            <div data-testid="spinner" className="size-10 rounded-lg bg-linear-to-r from-accent to-teal-400 animate-spin" />
            <Button testID="block-js" label="Block JS 2 s" onPress={() => blockJs(2000)} />
          </div>
          <div className="relative w-[420px] h-40 rounded-2xl overflow-hidden bg-surface">
            <div className="absolute left-2 top-4 size-28 rounded-full bg-rose-400 loop-drift" />
            <div className="absolute left-40 top-8 size-28 rounded-full bg-sky-400 loop-drift" />
            <div className="absolute left-72 top-2 size-28 rounded-full bg-amber-300 loop-drift" />
            <div data-testid="glass" className="absolute left-14 top-12 flex items-center justify-center w-72 h-16 rounded-2xl backdrop-blur-lg bg-white/20 border border-white/40">
              <span className="text-base font-semibold text-white">Backdrop blur</span>
            </div>
          </div>
        </Card>
        <Card title="ON THE COMPOSITOR THREAD: SCROLL-LINKED AND DRAG">
          <div className="flex gap-4">
            <div className="flex flex-col w-56 h-56 rounded-xl overflow-hidden bg-canvas [timeline-scope:--feed]">
              <div className="feed-header flex items-center px-3 h-12 bg-accent text-sm font-semibold text-white origin-left">Scroll me</div>
              <div data-testid="feed" className="feed-scroller grow min-h-0 overflow-auto">
                {Array.from({ length: 30 }, (_, i) => (
                  <div key={i} className="text-sm text-ink px-3 py-1.5">{`Feed line ${i + 1}`}</div>
                ))}
              </div>
            </div>
            <Drag />
          </div>
        </Card>
      </div>
    </div>
  );
}
