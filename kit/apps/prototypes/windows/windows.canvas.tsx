// Windows: opening and closing, to try (T146). A small desktop with one window that opens and
// closes on demand, with the animations of motion.ts and controls for each of their numbers; the
// research behind them is kit/docs/proposals/window-animations.md. A trial for the desktop's
// windows: nothing else in the product animates its entrance because of it (D62), and the Desktop
// prototypes' windows are untouched.
//
// How it plays. The renderer moves the window on its springs (the `spring` prop of each of the
// four nested elements, motion.ts): a close during an opening retargets them from where they are
// drawn, keeping their speed, so nothing jumps. The one exception is the stretch, a scale along
// one axis, which the renderer sets at once: the page steps it itself, about every 8 ms, from the
// value it last set (a turn back keeps its place, not its speed). The scrubber holds an opening or
// a closing at any point from 0 to 1 (the longest spring's duration): those commits land at once.
//
// Knobs (for agents and checks; the controls on the page set the same ones): kind, shown, loop,
// hold (null, or 0 to 1), holdSide, slow, reduce, chrome, wallpaper, dim, perspective, and open
// and close (a side's settings, null for the kind's defaults).
import { useEffect, useRef, useState, type ReactNode } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { addKeyListener, instantly, notifyOnNextCommit } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, RadioGroup, SegmentedControl, Slider, Switch, WindowChromeContext } from "@rouge-kit/components";
import { Files } from "../files/Files.tsx";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { Poster, POPUP, material } from "../materials/material.tsx";
import { chromeMaterial } from "../materials/desktop.tsx";
import {
  CURVES, DEFAULTS, KINDS, PERSPECTIVE, REST, edges, plan, planSettle, scrubPose, springAt, turnedBack,
  type Curve, type Direction, type Geometry, type Kind, type Plan, type Pose, type Settings, type Side, type Spring, type Springs,
} from "./motion.ts";

const GROUP = "Prototypes/Windows";
// The desktop, the window on it and the dock icon it opens from (the first tile, Files).
const DESK_W = 900, DESK_H = 560, MENU_H = 28;
const WIN = { x: 150, y: 64, w: 600, h: 380 };
const TILE = 48, DOCK_GAP = 6, DOCK_PAD = 6, TILES = 4;
const DOCK_W = TILES * TILE + (TILES - 1) * DOCK_GAP + 2 * DOCK_PAD;
const DOCK = { x: (DESK_W - DOCK_W) / 2, y: DESK_H - 8 - (TILE + 2 * DOCK_PAD) };
const ICON_CENTRE: [number, number] = [DOCK.x + DOCK_PAD + TILE / 2, DOCK.y + DOCK_PAD + TILE / 2];
export const GEOMETRY: Geometry = {
  w: WIN.w, h: WIN.h, icon: TILE,
  dock: [ICON_CENTRE[0] - (WIN.x + WIN.w / 2), ICON_CENTRE[1] - (WIN.y + WIN.h / 2)],
};
const PANEL_W = 380;

const SLOWS = [{ value: "1", label: "1×" }, { value: "5", label: "5× slower" }, { value: "10", label: "10× slower" }];
const SIDES: { value: Direction; label: string }[] = [{ value: "open", label: "Opening" }, { value: "close", label: "Closing" }];
const CHROMES = [{ value: "material", label: "Translucent" }, { value: "opaque", label: "Opaque" }] as const;
const WALLPAPERS = [{ value: "picture", label: "Picture" }, { value: "plain", label: "Plain" }] as const;

const DockTile = tiwi.view`flex items-center justify-center size-12 rounded-xl corner-continuous ${{ hue: { blue: "bg-[#3b82c4]", green: "bg-[#3faa5a]", orange: "bg-orange-400", violet: "bg-violet-500" } }}`;
const Panel = tiwi.view`flex flex-col gap-2.5 p-4 rounded-xl corner-continuous bg-surface-1 border-hairline border-line-1`;
const Heading = tiwi.text`text-xs font-semibold text-primary`;
const Note = tiwi.text`text-xs text-secondary whitespace-normal`;
const RowBox = tiwi.view`flex flex-row items-center gap-2 h-6`;
const RowLabel = tiwi.text`text-xs text-secondary w-24 shrink-0`;
const RowValue = tiwi.text`text-xs text-primary tabular-nums text-end w-14 shrink-0`;

function Row({ label, children, value }: { label: string; children: ReactNode; value?: string }) {
  return (
    <RowBox>
      <RowLabel>{label}</RowLabel>
      <view className="grow min-w-0">{children}</view>
      {value === undefined ? null : <RowValue>{value}</RowValue>}
    </RowBox>
  );
}

function NumberRow({ label, value, min, max, step, unit, onChange, testID }: { label: string; value: number; min: number; max: number; step: number; unit: string; onChange: (v: number) => void; testID: string }) {
  const shown = unit === "×" ? `${value.toFixed(2)}×` : unit === "s" ? `${Math.round(value * 1000)} ms` : `${+value.toFixed(2)}${unit}`;
  return (
    <Row label={label} value={shown}>
      <Slider value={value} min={min} max={max} step={step} label={label} size="small" onChange={onChange} testID={testID} />
    </Row>
  );
}

/** One direction's controls. */
function SideControls({ dir, side, kind, onChange }: { dir: Direction; side: Side; kind: Kind; onChange: (s: Side) => void }) {
  const set = (k: keyof Side) => (v: number | Curve) => onChange({ ...side, [k]: v });
  const tilted = kind === "top" || kind === "stretch" || kind === "glide";
  const id = (k: string) => `wa-${dir}-${k}`;
  return (
    <view className="flex flex-col gap-1">
      <Heading>{dir === "open" ? "Opening" : "Closing"}</Heading>
      <NumberRow label="Duration" value={side.duration} min={0.05} max={1} step={0.01} unit="s" onChange={set("duration")} testID={id("duration")} />
      {tilted ? <NumberRow label="Tilt" value={side.tilt} min={0} max={12} step={0.5} unit="°" onChange={set("tilt")} testID={id("tilt")} /> : null}
      {kind === "top" || kind === "stretch" ? <NumberRow label={dir === "open" ? "Bottom lags" : "Top leads"} value={side.lag} min={1} max={2.5} step={0.05} unit="×" onChange={set("lag")} testID={id("lag")} /> : null}
      {kind !== "none" ? <NumberRow label={kind === "top" || kind === "stretch" || kind === "dock" ? "Start scale" : "Scale"} value={side.scale} min={0} max={1} step={0.01} unit="" onChange={set("scale")} testID={id("scale")} /> : null}
      {kind !== "none" ? <NumberRow label={dir === "open" ? "Rise" : "Drop"} value={side.rise} min={0} max={40} step={1} unit=" pt" onChange={set("rise")} testID={id("rise")} /> : null}
      {kind !== "none" ? (
        <Row label="Curve">
          <SegmentedControl options={CURVES.map((c) => ({ value: c.value, label: c.label }))} value={side.curve} onChange={(v) => set("curve")(v)} label={`${dir === "open" ? "Opening" : "Closing"} curve`} size="small" equal testID={id("curve")} />
        </Row>
      ) : null}
    </view>
  );
}

const clampSpring = (s: Spring | null) => (s ? ([s[0], s[1]] as [number, number]) : undefined);

/** The window, through its four elements (motion.ts). */
function AnimatedWindow({ pose, sy, springs, perspective, paint }: { pose: Pose; sy: number; springs: Springs; perspective: number; paint: Record<string, unknown> | undefined }) {
  const pivot = pose.pivot;
  return (
    <view testID="wa-window" style={{ abs: [WIN.x, WIN.y], w: WIN.w, h: WIN.h }}>
      <view testID="wa-fade" style={{ opacity: pose.opacity }} spring={clampSpring(springs.fade)}>
        <view testID="wa-travel" style={{ off: [pose.dx, pose.dy] }} spring={clampSpring(springs.travel)}>
          <view testID="wa-zoom" style={{ scale: pose.scale, transformOrigin: pivot }} spring={clampSpring(springs.zoom)}>
            <view testID="wa-tilt" style={{ rotateX: pose.rotx, perspective, transformOrigin: pivot, scaleY: sy }} spring={clampSpring(springs.tilt)}>
              <WindowChromeContext.Provider value={{ material: paint }}>
                <Files width={WIN.w} height={WIN.h} active testID="wa-files" />
              </WindowChromeContext.Provider>
            </view>
          </view>
        </view>
      </view>
    </view>
  );
}

type Phase = "hidden" | "opening" | "open" | "closing";

export const WindowAnimations = entry("Windows: opening and closing (try)", () => {
  const k = useKnobs({
    kind: knob<Kind>("top", KINDS.map((x) => x.value)),
    shown: knob<boolean>(true, [true, false]),
    loop: knob<boolean>(false, [true, false]),
    hold: null as number | null,
    holdSide: knob<Direction>("open", ["open", "close"]),
    slow: knob<number>(1, [1, 5, 10]),
    reduce: knob<boolean>(false, [true, false]),
    chrome: knob<"material" | "opaque">("material", ["material", "opaque"]),
    wallpaper: knob<"picture" | "plain">("picture", ["picture", "plain"]),
    dim: knob<boolean>(false, [true, false]),
    perspective: PERSPECTIVE,
    open: null as Side | null,
    close: null as Side | null,
  });
  const settings: Settings = {
    kind: k.kind, open: k.open ?? DEFAULTS[k.kind].open, close: k.close ?? DEFAULTS[k.kind].close,
    perspective: k.perspective, slow: k.slow, reduce: k.reduce,
  };
  const settingsRef = useRef(settings);
  settingsRef.current = settings;

  // What is drawn: mounted or not, the elements' targets and springs, the stretch.
  const [mounted, setMounted] = useState(k.shown);
  const [pose, setPose] = useState<Pose>(REST);
  const [springs, setSprings] = useState<Springs>({ fade: null, travel: null, zoom: null, tilt: null });
  const [sy, setSy] = useState(1);
  const [phase, setPhase] = useState<Phase>(k.shown ? "open" : "hidden");
  const phaseRef = useRef(phase);
  phaseRef.current = phase;
  const poseRef = useRef(pose);
  poseRef.current = pose;
  // The opening under way, for a turn back; a counter that cancels stale timers.
  const opening = useRef<Plan | null>(null);
  const gen = useRef(0);
  const syNow = useRef(1);
  const stepper = useRef<ReturnType<typeof setInterval> | null>(null);

  // The stretch, stepped by the page (the renderer sets a scale along one axis at once).
  const stepTo = (to: number, s: Spring | null) => {
    if (stepper.current) clearInterval(stepper.current);
    stepper.current = null;
    const from = syNow.current;
    if (!s || from === to) { syNow.current = to; instantly(() => setSy(to)); return; }
    const t0 = Date.now();
    stepper.current = setInterval(() => {
      const t = (Date.now() - t0) / 1000;
      const x = springAt(s, t);
      const v = t > s[0] * 3 ? to : from + (to - from) * x;
      syNow.current = v;
      instantly(() => setSy(v));
      if (v === to && stepper.current) { clearInterval(stepper.current); stepper.current = null; }
    }, 8);
  };
  useEffect(() => () => { if (stepper.current) clearInterval(stepper.current); }, []);

  const after = (ms: number, fn: () => void) => {
    const g = ++gen.current;
    setTimeout(() => { if (g === gen.current) fn(); }, ms);
  };

  const open = async () => {
    const s = settingsRef.current;
    const pl = plan(s, "open", GEOMETRY);
    const settle = planSettle(pl) * 1000;
    const rest: Pose = { ...REST, pivot: phaseRef.current === "closing" ? poseRef.current.pivot : pl.hidden.pivot };
    if (phaseRef.current === "hidden") {
      if (settle === 0) {
        instantly(() => { setSprings(pl.springs); setPose(rest); setMounted(true); setPhase("open"); });
        return;
      }
      // Drawn first at the opening's start, then moved to rest from there.
      const drawn = Promise.race([notifyOnNextCommit(), new Promise((r) => setTimeout(r, 100))]);
      gen.current++;
      syNow.current = pl.hidden.sy;
      instantly(() => { setSprings(pl.springs); setPose(pl.hidden); setSy(pl.hidden.sy); setMounted(true); setPhase("opening"); });
      await drawn;
    }
    opening.current = pl;
    setSprings(pl.springs);
    setPose(rest);
    stepTo(1, pl.springs.tilt);
    setPhase("opening");
    after(settle + 50, () => { opening.current = null; setPhase("open"); });
  };

  const close = () => {
    const s = settingsRef.current;
    const pl = plan(s, "close", GEOMETRY);
    const settle = planSettle(pl) * 1000;
    if (settle === 0) {
      gen.current++;
      instantly(() => { setMounted(false); setPhase("hidden"); });
      return;
    }
    // Turned back during its opening: back the way it came (same pivot), on the closing's springs.
    const to = phaseRef.current === "opening" && opening.current ? turnedBack(opening.current) : pl.hidden;
    setSprings(pl.springs);
    setPose(to);
    stepTo(to.sy, pl.springs.tilt);
    setPhase("closing");
    opening.current = null;
    after(settle + 50, () => { instantly(() => { setMounted(false); setPose(REST); setPhase("hidden"); }); syNow.current = 1; setSy(1); });
  };

  // `shown` drives it: the buttons, the key, the loop and the checks set it.
  const first = useRef(true);
  useEffect(() => {
    if (first.current) { first.current = false; return; }
    if (k.hold !== null) return;
    if (k.shown) void open(); else close();
  }, [k.shown]);

  // The loop: open, hold, close, hold, again.
  useEffect(() => {
    if (!k.loop || k.hold !== null) return;
    if (phase === "open" || phase === "hidden") {
      const t = setTimeout(() => setKnobs({ shown: phase === "hidden" }), 500 * Math.max(1, k.slow / 2));
      return () => clearTimeout(t);
    }
  }, [k.loop, phase, k.hold, k.slow]);

  // The key: O opens and closes.
  useEffect(() => addKeyListener((e) => {
    if (e.key.toLowerCase() === "o" && !e.cmd && !e.alt && !e.ctrl) setKnobs({ shown: !(phaseRef.current === "open" || phaseRef.current === "opening") });
  }), []);

  // Holding a point of an opening or a closing: drawn at once.
  const held = k.hold === null ? null : scrubPose(settings, k.holdSide, GEOMETRY, k.hold);
  useEffect(() => {
    if (!held) return;
    gen.current++;
    if (stepper.current) { clearInterval(stepper.current); stepper.current = null; }
    syNow.current = held.sy;
    instantly(() => { setSprings({ fade: null, travel: null, zoom: null, tilt: null }); setPose(held); setSy(held.sy); setMounted(true); setPhase("open"); });
  }, [k.hold, k.holdSide, JSON.stringify(settings)]);
  // Let go: back to rest, or hidden, as `shown` says, at once.
  const wasHeld = useRef(false);
  useEffect(() => {
    if (k.hold !== null) { wasHeld.current = true; return; }
    if (!wasHeld.current) return;
    wasHeld.current = false;
    syNow.current = 1;
    instantly(() => { setPose(REST); setSy(1); setMounted(k.shown); setPhase(k.shown ? "open" : "hidden"); });
  }, [k.hold]);

  const paint = k.chrome === "material" ? chromeMaterial("a") : undefined;
  const bar = material(POPUP, 0.8, 30, 1);
  const showing = phase === "open" || phase === "opening";
  const e = held ? edges(held, GEOMETRY, settings.perspective) : null;
  const geometryLine = e
    ? `Held at ${k.hold!.toFixed(2)} of the ${k.holdSide === "open" ? "opening" : "closing"}: top edge ${e.top.y.toFixed(1)} pt from its place, ${e.top.w.toFixed(1)} pt wide; bottom edge ${e.bottom.y.toFixed(1)} pt from its place, ${e.bottom.w.toFixed(1)} pt wide; opacity ${held!.opacity.toFixed(2)}.`
    : `The window is ${phase}. Press Open and Close, or O; hold a point with the scrubber.`;
  const kindNote = settings.reduce ? "Reduced motion: a 150 ms fade, nothing else." : KIND_NOTES[settings.kind];

  return (
    <view className="flex flex-row gap-4">
      <view className="flex flex-col gap-2" style={{ w: DESK_W }}>
        <view testID="wa-desktop" className="relative overflow-hidden rounded-lg" style={{ w: DESK_W, h: DESK_H }}>
          {k.wallpaper === "picture" ? <Poster w={DESK_W} h={DESK_H} seed={8} label="" /> : <view className="bg-[#6b7a8f]" style={{ abs: [0, 0], w: DESK_W, h: DESK_H }} />}
          {k.dim ? <view className="bg-black" style={{ abs: [0, 0], w: DESK_W, h: DESK_H, opacity: showing && mounted ? 0.18 : 0 }} spring={clampSpring(springs.fade)} /> : null}
          {mounted ? <AnimatedWindow pose={pose} sy={sy} springs={springs} perspective={settings.perspective} paint={paint} /> : null}
          <view className="flex flex-row items-center gap-4 px-4 border-b-hairline border-line-1" style={{ abs: [0, 0], w: DESK_W, h: MENU_H, ...bar }}>
            <text className="text-[13px] font-semibold text-primary">Files</text>
            {["File", "Edit", "View", "Window", "Help"].map((m) => <text key={m} className="text-[13px] text-primary">{m}</text>)}
          </view>
          <view testID="wa-dock" className="flex flex-row items-end gap-1.5 p-1.5 rounded-[18px] corner-continuous border-hairline border-line-1" style={{ abs: [DOCK.x, DOCK.y], ...bar }}>
            <DockTile $hue="blue" testID="wa-dock-files" /><DockTile $hue="green" /><DockTile $hue="orange" /><DockTile $hue="violet" />
          </view>
        </view>
        <Note testID="wa-geometry" style={{ w: DESK_W }}>{geometryLine}</Note>
        <Note style={{ w: DESK_W }}>{kindNote}</Note>
      </view>
      <Panel style={{ w: PANEL_W }}>
        <view className="flex flex-row items-center gap-2">
          <Button onPress={() => setKnobs({ hold: null, shown: true })} testID="wa-open">Open</Button>
          <Button onPress={() => setKnobs({ hold: null, shown: false })} testID="wa-close">Close</Button>
          <view className="grow" />
          <Switch checked={k.loop} onChange={(v) => setKnobs({ loop: v, hold: null })} size="small" testID="wa-loop">Loop</Switch>
        </view>
        <RadioGroup options={KINDS} value={k.kind} onChange={(v) => setKnobs({ kind: v, open: null, close: null })} label="Animation" size="small" testID="wa-kind" />
        <Row label="Slow motion">
          <SegmentedControl options={SLOWS} value={String(k.slow)} onChange={(v) => setKnobs({ slow: Number(v) })} label="Slow motion" size="small" equal testID="wa-slow" />
        </Row>
        <Row label="Reduce motion">
          <Switch checked={k.reduce} onChange={(v) => setKnobs({ reduce: v })} label="Reduce motion" testID="wa-reduce" />
        </Row>
        <Row label="Hold a point">
          <view className="flex flex-row items-center gap-2">
            <Switch checked={k.hold !== null} onChange={(v) => setKnobs({ hold: v ? 0.5 : null })} label="Hold a point" testID="wa-hold-on" />
            <SegmentedControl options={SIDES} value={k.holdSide} onChange={(v) => setKnobs({ holdSide: v })} label="Hold which" size="small" testID="wa-hold-side" />
          </view>
        </Row>
        <Row label="Point" value={k.hold === null ? "–" : k.hold.toFixed(2)}>
          <Slider value={k.hold ?? 0} min={0} max={1} step={0.01} label="Point of the animation" size="small" onChange={(v) => setKnobs({ hold: v })} testID="wa-hold" />
        </Row>
        <SideControls dir="open" side={settings.open} kind={settings.kind} onChange={(s) => setKnobs({ open: s })} />
        <SideControls dir="close" side={settings.close} kind={settings.kind} onChange={(s) => setKnobs({ close: s })} />
        {settings.kind === "top" || settings.kind === "stretch" || settings.kind === "glide" ? (
          <NumberRow label="Perspective" value={k.perspective} min={300} max={3000} step={50} unit=" pt" onChange={(v) => setKnobs({ perspective: v })} testID="wa-perspective" />
        ) : null}
        <Row label="Chrome">
          <SegmentedControl options={[...CHROMES]} value={k.chrome} onChange={(v) => setKnobs({ chrome: v })} label="Chrome" size="small" equal testID="wa-chrome" />
        </Row>
        <Row label="Wallpaper">
          <SegmentedControl options={[...WALLPAPERS]} value={k.wallpaper} onChange={(v) => setKnobs({ wallpaper: v })} label="Wallpaper" size="small" equal testID="wa-wallpaper" />
        </Row>
        <Row label="Dim behind">
          <Switch checked={k.dim} onChange={(v) => setKnobs({ dim: v })} label="Dim what is behind while open" testID="wa-dim" />
        </Row>
      </Panel>
    </view>
  );
}, { group: GROUP, size: [DESK_W + 16 + PANEL_W, 760], padding: 24, background: "sunken", db: FILES, now: NOW });

const KIND_NOTES: Record<Kind, string> = {
  none: "None: the window appears whole and is gone at once, as today.",
  fade: "Fade and scale: opacity and a small scale about the centre, the plain baseline (KDE's Scale and GNOME's close are of this kind).",
  top: "Top first (tilt): out of the dock icon, the bottom edge tipped away about the top edge; the tilt settles slower than the zoom, so the top edge is home first. Closing, the top edge leaves first. Inspired by the phone's app launch (the research, section 2.2).",
  stretch: "Top first (stretch): the same timings, the bottom edge where the tilt would put it, by a vertical stretch about the top edge with no perspective. The recording studied shows the top edge leading but not which of the two this is.",
  glide: "Glide: KDE's effect with its numbers: a 3° tilt about the top edge, pushed back a little, from 40% opacity, 160 ms; closing about the bottom edge.",
  dock: "From the dock: a plain zoom out of the icon and back into it, no tilt.",
};
