// Windows: opening and closing, to try (T146, T1116). A desktop with one window that opens and
// closes on demand, with the animations of motion.ts and controls for each of their numbers; the
// research behind them is kit/docs/proposals/window-animations.md. A trial for the desktop's
// windows: nothing else in the product animates its entrance because of it (D62), and the Desktop
// prototypes' windows are untouched.
//
// The desktop is made of its own parts, so that it stays as they are (T1116): the real menu bar
// (desktopBar.tsx), the real Files as the window that opens (filesWindow.tsx), Messages behind it,
// on T612's wallpapers with their tint (desktopBack.tsx), and the dock round's dock (desktopDock.tsx).
// Files' icon in the dock opens the window, and the window's close control closes it. What is used
// at each try is above the desktop, the finer numbers under it.
//
// How it plays. The renderer moves the window on its springs (the `spring` prop of each of the
// four nested elements, motion.ts): a close during an opening retargets them from where they are
// drawn, keeping their speed, so nothing jumps. The one exception is the stretch, a scale along
// one axis, which the renderer sets at once: the page steps it itself, about every 8 ms, from the
// value it last set (a turn back keeps its place, not its speed). The scrubber holds an opening or
// a closing at any point from 0 to 1 (the longest spring's duration): those commits land at once.
//
// Knobs (for agents and checks; the controls on the page set the same ones): kind, shown, loop,
// turnBack (an opening closes at half its span), hold (null, or 0 to 1), holdSide, slow, reduce, chrome, wallpaper, dim, perspective, open
// and close (a side's settings, null for the kind's defaults), and openFade and closeFade (a side's
// opacity, motion.ts's Fade, null for the kind's own; T183).
//
// The opacity (T183): on the kind's spring the renderer moves it, as before; on another curve, or
// after a delay, the page steps it itself like the stretch (the renderer moves a change only on a
// spring, and at once), from the value it last set. The line under the opacity panels holds every
// setting (`#wa-settings`, its text readable from the inspect interface).
import { useEffect, useRef, useState, type FC, type ReactNode } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { addKeyListener, instantly, notifyOnNextCommit } from "@rouge-kit/react";
import type { Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Button, SegmentedControl, Slider, Switch } from "@rouge-kit/components";
import { AREA_H } from "../dock/dock-geometry.ts";
import { WALLPAPER_CHOICES } from "../materials/tint-switches.ts";
import { FIXTURE as MESSAGES, NOW } from "../messages/fixture.ts";
import { DesktopBack } from "./desktopBack.tsx";
import { DesktopBar } from "./desktopBar.tsx";
import { DesktopDock } from "./desktopDock.tsx";
import { FilesWindow } from "./filesWindow.tsx";
import { WindowGlass, setGlassPose } from "./windowGlass.tsx";
import {
  CURVES, DEFAULTS, KINDS, ORIGINS, PERSPECTIVE, REST, defaultFade, describe, edges, movePose, plan, planSettle, scrubPose, scrubSpan, turnedBack,
  type Curve, type Direction, type Fade, type Kind, type Origin, type Plan, type Pose, type Settings, type Side, type Spring, type Springs,
} from "./motion.ts";
import { OpacityControls } from "./opacityControls.tsx";
import { DESK_H, DESK_W, GEOMETRY, MENU_H, WIN } from "./layout.ts";
import type { SceneWallpaper } from "./scenePaint.ts";

//
// Types.
//

type Phase = "hidden" | "opening" | "open" | "closing";

//
// Constants.
//

const GROUP = "Prototypes/Windows";
/** The panels under the desktop: four side by side, each side's movement and its opacity (T183), and
 *  the opacity's plots, less their padding. */
const PANEL_W = (DESK_W - 3 * 16) / 4;
const OPACITY_PLOT_W = PANEL_W - 32;

const SLOWS = [{ value: "1", label: "1×" }, { value: "5", label: "5× slower" }, { value: "10", label: "10× slower" }];
const SIDES: { value: Direction; label: string }[] = [{ value: "open", label: "Opening" }, { value: "close", label: "Closing" }];
const CHROMES = [{ value: "material", label: "Translucent" }, { value: "opaque", label: "Opaque" }] as const;
const WALLPAPERS: { value: SceneWallpaper; label: Text }[] = [...WALLPAPER_CHOICES, { value: "plain", label: "Plain" }];

// The buttons, the dock's icon and the window's own control: they let go of a held point first.
const openIt = () => setKnobs({ hold: null, shown: true });
const closeIt = () => setKnobs({ hold: null, shown: false });

const clampSpring = (s: Spring | null) => (s ? ([s[0], s[1]] as [number, number]) : undefined);

const KIND_NOTES: Record<Kind, string> = {
  none: "None: the window appears whole and is gone at once, as today.",
  standard: "Standard: the desktop's motion for what appears in place, as our menus and popovers have it: a fade and a 4% scale about the center on one spring with no bounce, 250 ms in and 200 ms out.",
  fade: "Fade and scale: opacity and a small scale about the center, the plain baseline (KDE's Scale and GNOME's close are of this kind).",
  top: "Top first (tilt): out of the dock icon, the bottom edge tipped away about the top edge; the tilt settles slower than the zoom, so the top edge is home first. Closing, the top edge leaves first. Inspired by the phone's app launch.",
  stretch: "Top first (stretch): the same timings, with the top edge on the quicker spring and the bottom edge on the slower one, by a vertical stretch about the top edge with no perspective. The recording studied shows the top edge leading but not which of the two this is.",
  glide: "Glide: KDE's effect with its numbers: a 3° tilt about the top edge, pushed back a little, from 40% opacity, 160 ms; closing about the bottom edge.",
  dock: "From the dock: a plain zoom out of the icon and back into it, no tilt.",
};

//
// Props.
//

interface CellProps {
  readonly label: string;
  readonly children: ReactNode;
}

interface RowProps {
  readonly label: string;
  readonly value?: string;
  readonly children: ReactNode;
}

interface NumberRowProps {
  readonly label: string;
  readonly value: number;
  readonly min: number;
  readonly max: number;
  readonly step: number;
  readonly unit: string;
  readonly testID: string;
  readonly onChange: (v: number) => void;
}

interface SideControlsProps {
  readonly dir: Direction;
  readonly side: Side;
  readonly kind: Kind;
  /** One for both sides: it is in the opening's panel. */
  readonly perspective: number;
  readonly onChange: (s: Side) => void;
}

interface AnimatedWindowProps {
  readonly pose: Pose;
  readonly sy: number;
  readonly opacity: number;
  readonly springs: Springs;
  readonly perspective: number;
  /** The chrome is translucent: the desktop is blurred under it. */
  readonly hasGlass: boolean;
  readonly children: ReactNode;
}

//
// Style.
//

const Panel = tiwi.view`
  flex
  flex-col
  gap-1
  p-4
  rounded-xl
  corner-continuous
  border-hairline
  border-line-1
`;

const Heading = tiwi.text`
  text-xs
  font-semibold
  text-primary
  h-6
  leading-6
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

const SettingsLine = tiwi.text`
  text-xs
  text-primary
  whitespace-normal
  select-text
`;

const Panels = tiwi.view`
  flex
  flex-row
  gap-4
`;

const RowBox = tiwi.view`
  flex
  flex-row
  items-center
  gap-2
  h-6
`;

const RowLabel = tiwi.text`
  text-xs
  text-secondary
  w-20
  shrink-0
`;

const RowValue = tiwi.text`
  text-xs
  text-primary
  tabular-nums
  text-end
  w-14
  shrink-0
`;

const RowControl = tiwi.view`
  grow
  min-w-0
`;

const Layout = tiwi.view`
  flex
  flex-col
  gap-4
`;

// What is tried most, over the desktop, and the rest of the switches, under it.
const Strip = tiwi.view`
  flex
  flex-row
  items-end
  gap-5
`;

const CellBox = tiwi.view`
  flex
  flex-col
  items-start
  gap-1
`;

const CellControl = tiwi.view`
  flex
  flex-row
  items-center
  gap-2
  h-6
`;

const Point = tiwi.view`
  w-[200px]
`;

const Notes = tiwi.view`
  flex
  flex-col
  gap-1
`;

// The screen: black under the menu bar and in the corners of the area under it, as on the desktop.
const Desk = tiwi.view`
  relative
  overflow-hidden
  bg-black
`;

const Area = tiwi.view`
  absolute
  overflow-hidden
  rounded-[16px]
  corner-continuous
`;

// What is behind the window, dimmed while it is open.
const Dim = tiwi.view`
  bg-black
`;

//
// Component.
//

const Cell: FC<CellProps> = props => {
  const { label, children } = props;
  return (
    <CellBox>
      <Note>{label}</Note>
      <CellControl>{children}</CellControl>
    </CellBox>
  );
};


const Row: FC<RowProps> = props => {
  const { label, value, children } = props;
  return (
    <RowBox>
      <RowLabel>{label}</RowLabel>
      <RowControl>{children}</RowControl>
      {value === undefined ? undefined : <RowValue>{value}</RowValue>}
    </RowBox>
  );
};


const NumberRow: FC<NumberRowProps> = props => {
  const { label, value, min, max, step, unit, testID, onChange } = props;
  const shown = unit === "×" ? `${value.toFixed(2)}×` : unit === "s" ? `${Math.round(value * 1000)} ms` : `${+value.toFixed(2)}${unit}`;
  return (
    <Row label={label} value={shown}>
      <Slider value={value} min={min} max={max} step={step} label={label} size="small" onChange={onChange} testID={testID} />
    </Row>
  );
};


/** One direction's controls. */
const SideControls: FC<SideControlsProps> = props => {
  const { dir, side, kind, perspective, onChange } = props;
  const set = (k: keyof Side) => (v: number | Curve) => onChange({ ...side, [k]: v });
  // The stretch reading has no tilt: its bottom edge lags by the stretch alone.
  const isTilted = kind === "top" || kind === "glide";
  const id = (k: string) => `wa-${dir}-${k}`;
  return (
    <Panel style={{ w: PANEL_W }}>
      <Heading>{dir === "open" ? "Opening" : "Closing"}</Heading>
      <NumberRow label="Duration" value={side.duration} min={0.05} max={1} step={0.01} unit="s" onChange={set("duration")} testID={id("duration")} />
      {isTilted ? <NumberRow label="Tilt" value={side.tilt} min={0} max={12} step={0.5} unit="°" onChange={set("tilt")} testID={id("tilt")} /> : undefined}
      {kind === "top" || kind === "stretch" ? <NumberRow label={dir === "open" ? "Bottom lags" : "Top leads"} value={side.lag} min={1} max={2.5} step={0.05} unit="×" onChange={set("lag")} testID={id("lag")} /> : undefined}
      {kind !== "none" ? <NumberRow label={kind === "top" || kind === "stretch" || kind === "dock" ? "Start scale" : "Scale"} value={side.scale} min={0} max={1} step={0.01} unit="" onChange={set("scale")} testID={id("scale")} /> : undefined}
      {kind !== "none" ? <NumberRow label={dir === "open" ? "Rise" : "Drop"} value={side.rise} min={0} max={40} step={1} unit=" pt" onChange={set("rise")} testID={id("rise")} /> : undefined}
      {kind !== "none" ? (
        <Row label="Curve">
          <SegmentedControl options={CURVES.map((c) => ({ value: c.value, label: c.label }))} value={side.curve} onChange={(v) => set("curve")(v)} label={`${dir === "open" ? "Opening" : "Closing"} curve`} size="small" testID={id("curve")} />
        </Row>
      ) : undefined}
      {dir === "open" && (isTilted || kind === "stretch") ? <NumberRow label="Perspective" value={perspective} min={300} max={3000} step={50} unit=" pt" onChange={(v) => setKnobs({ perspective: v })} testID="wa-perspective" /> : undefined}
    </Panel>
  );
};


/** The window, through its four elements (motion.ts). */
const AnimatedWindow: FC<AnimatedWindowProps> = props => {
  const { pose, sy, opacity, springs, perspective, hasGlass, children } = props;
  const pivot = pose.pivot;
  return (
    <view testID="wa-window" style={{ abs: [WIN.x, WIN.y], w: WIN.w, h: WIN.h }}>
      <view testID="wa-travel" style={{ off: [pose.dx, pose.dy] }} spring={clampSpring(springs.travel)}>
        <view testID="wa-zoom" style={{ scale: pose.scale, transformOrigin: pivot }} spring={clampSpring(springs.zoom)}>
          {hasGlass ? <WindowGlass perspective={perspective} /> : undefined}
          <view testID="wa-fade" style={{ opacity }} spring={clampSpring(springs.fade)}>
            <view testID="wa-tilt" style={{ rotateX: pose.rotx, perspective, transformOrigin: pivot, scaleY: sy }} spring={clampSpring(springs.tilt)}>
              {children}
            </view>
          </view>
        </view>
      </view>
    </view>
  );
};


//
// Entries.
//

export const WindowAnimations = entry("Windows: opening and closing (try)", () => {
  const k = useKnobs({
    kind: knob<Kind>("top", KINDS.map((x) => x.value)),
    shown: knob<boolean>(true, [true, false]),
    loop: knob<boolean>(false, [true, false]),
    turnBack: knob<boolean>(false, [true, false]),
    from: knob<Origin>("dock", ["dock", "place", "center"]),
    hold: null as number | null,
    holdSide: knob<Direction>("open", ["open", "close"]),
    slow: knob<number>(1, [1, 5, 10]),
    reduce: knob<boolean>(false, [true, false]),
    chrome: knob<"material" | "opaque">("material", ["material", "opaque"]),
    wallpaper: knob<SceneWallpaper>("warm", WALLPAPERS.map((x) => x.value)),
    dim: knob<boolean>(false, [true, false]),
    perspective: PERSPECTIVE,
    open: null as Side | null,
    close: null as Side | null,
    openFade: null as Fade | null,
    closeFade: null as Fade | null,
  });
  const settings: Settings = {
    kind: k.kind, open: k.open ?? DEFAULTS[k.kind].open, close: k.close ?? DEFAULTS[k.kind].close,
    perspective: k.perspective, slow: k.slow, reduce: k.reduce, from: k.from,
    openFade: k.openFade ?? undefined, closeFade: k.closeFade ?? undefined,
  };
  const settingsRef = useRef(settings);
  settingsRef.current = settings;
  const turnBackRef = useRef(k.turnBack);
  turnBackRef.current = k.turnBack;

  // What is drawn: mounted or not, the elements' targets and springs, the stretch.
  const [mounted, setMounted] = useState(k.shown);
  const [pose, setPose] = useState<Pose>(REST);
  const [springs, setSprings] = useState<Springs>({ fade: null, travel: null, zoom: null, tilt: null });
  const [sy, setSy] = useState(1);
  // The opacity while the page steps it (a stepped fade, motion.ts), else none: the pose's.
  const [stepped, setStepped] = useState<number | null>(null);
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

  // The stretch, stepped by the page (the renderer sets a scale along one axis at once): each
  // step works out the vertical scale that puts the far edge where its spring says (movePose).
  // `move` is the move under way, from which a turn back starts.
  const move = useRef<{ pl: Plan; from: Pose; to: Pose; t0: number } | null>(null);
  const stop = () => { if (stepper.current) clearInterval(stepper.current); stepper.current = null; };
  const current = (): Pose | null => {
    const m = move.current;
    return m ? movePose(m.pl, m.from, m.to, (Date.now() - m.t0) / 1000, GEOMETRY, settingsRef.current.perspective) : null;
  };
  // A stepped fade starts from where the opacity is drawn, in the caller's commit (the pose's
  // opacity would land at once), and is stepped like the stretch.
  const follow = (pl: Plan, from: Pose, to: Pose) => {
    stop();
    move.current = { pl, from, to, t0: Date.now() };
    setStepped(pl.fade ? from.opacity : null);
    if (!pl.stretch && syNow.current !== 1) { syNow.current = 1; instantly(() => setSy(1)); }
    setGlassPose(from);
    const end = planSettle(pl);
    stepper.current = setInterval(() => {
      const m = move.current!;
      const t = (Date.now() - m.t0) / 1000;
      const p = t >= end ? to : movePose(pl, from, to, t, GEOMETRY, settingsRef.current.perspective);
      if (pl.stretch) syNow.current = p.sy;
      instantly(() => { if (pl.stretch) setSy(p.sy); if (pl.fade) setStepped(p.opacity); setGlassPose(p); });
      if (t >= end) stop();
    }, 8);
  };
  useEffect(() => () => stop(), []);

  const after = (ms: number, fn: () => void) => {
    const g = ++gen.current;
    setTimeout(() => { if (g === gen.current) fn(); }, ms);
  };

  const open = async () => {
    const s = settingsRef.current;
    const pl = plan(s, "open", GEOMETRY);
    const settle = planSettle(pl) * 1000;
    const rest: Pose = { ...REST, pivot: phaseRef.current === "closing" ? poseRef.current.pivot : pl.hidden.pivot };
    const wasHidden = phaseRef.current === "hidden";
    if (wasHidden) {
      if (settle === 0) {
        instantly(() => { setSprings(pl.springs); setPose(rest); setStepped(null); setGlassPose(rest); setMounted(true); setPhase("open"); });
        return;
      }
      // Drawn first at the opening's start, then moved to rest from there.
      const drawn = Promise.race([notifyOnNextCommit(), new Promise((r) => setTimeout(r, 100))]);
      gen.current++;
      syNow.current = pl.hidden.sy;
      instantly(() => { setSprings(pl.springs); setPose(pl.hidden); setSy(pl.hidden.sy); setStepped(null); setGlassPose(pl.hidden); setMounted(true); setPhase("opening"); });
      await drawn;
    }
    opening.current = pl;
    const from = wasHidden ? pl.hidden : current() ?? pl.hidden;
    setSprings(pl.springs);
    setPose(rest);
    follow(pl, from, rest);
    setPhase("opening");
    after(settle + 50, () => { opening.current = null; setPhase("open"); });
    // "Close halfway through": an opening turned back at half its span, to see an interruption.
    if (turnBackRef.current) {
      const g = gen.current;
      setTimeout(() => { if (g === gen.current && phaseRef.current === "opening") setKnobs({ shown: false }); }, (scrubSpan(pl) * 1000) / 2);
    }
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
    const to = phaseRef.current === "opening" && opening.current ? turnedBack(opening.current, pl.hidden.opacity) : pl.hidden;
    const from = current() ?? { ...REST, pivot: to.pivot };
    setSprings(pl.springs);
    setPose(to);
    follow({ ...pl, hidden: to }, from, to);
    setPhase("closing");
    opening.current = null;
    after(settle + 50, () => { stop(); move.current = null; syNow.current = 1; instantly(() => { setMounted(false); setPose(REST); setSy(1); setStepped(null); setPhase("hidden"); }); });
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
    stop();
    // Where a move would start from if the hold is let go (current() reads it).
    const pl = plan(settings, k.holdSide, GEOMETRY);
    move.current = { pl, from: held, to: held, t0: Date.now() };
    opening.current = k.holdSide === "open" ? pl : null;
    syNow.current = held.sy;
    instantly(() => { setSprings({ fade: null, travel: null, zoom: null, tilt: null }); setPose(held); setSy(held.sy); setStepped(null); setGlassPose(held); setMounted(true); setPhase(k.holdSide === "open" ? "opening" : "closing"); });
  }, [k.hold, k.holdSide, JSON.stringify(settings)]);
  // Let go: an opening held while the window is to be shown plays on from the held point, and so
  // does a closing held while it is to be hidden; otherwise it lands at rest, or hidden, at once.
  const wasHeld = useRef(false);
  useEffect(() => {
    if (k.hold !== null) { wasHeld.current = true; return; }
    if (!wasHeld.current) return;
    wasHeld.current = false;
    if (k.shown && phaseRef.current === "opening") { void open(); return; }
    if (!k.shown && phaseRef.current === "closing") { close(); return; }
    stop();
    move.current = null;
    opening.current = null;
    syNow.current = 1;
    instantly(() => { setPose(REST); setSy(1); setStepped(null); setGlassPose(REST); setMounted(k.shown); setPhase(k.shown ? "open" : "hidden"); });
  }, [k.hold]);

  const showing = phase === "open" || phase === "opening";
  const e = held ? edges(held, GEOMETRY, settings.perspective) : null;
  const geometryLine = e
    ? `Held at ${k.hold!.toFixed(2)} of the ${k.holdSide === "open" ? "opening" : "closing"}: top edge ${e.top.y.toFixed(1)} pt from its place, ${e.top.w.toFixed(1)} pt wide; bottom edge ${e.bottom.y.toFixed(1)} pt from its place, ${e.bottom.w.toFixed(1)} pt wide; opacity ${held!.opacity.toFixed(2)}.`
    : undefined;
  const kindNote = settings.reduce ? "Reduced motion: a 150 ms fade, nothing else." : KIND_NOTES[settings.kind];

  return (
    <Layout>
      <Strip>
        <Cell label="Files">
          <Button size="small" onPress={openIt} testID="wa-open">Open</Button>
          <Button size="small" onPress={closeIt} testID="wa-close">Close</Button>
          <Switch isChecked={k.loop} onChange={(v) => setKnobs({ loop: v, hold: null })} size="small" testID="wa-loop">Loop</Switch>
        </Cell>
        <Cell label="Animation">
          <SegmentedControl options={KINDS} value={k.kind} onChange={(v) => setKnobs({ kind: v, open: null, close: null, openFade: null, closeFade: null })} label="Animation" size="small" testID="wa-kind" />
        </Cell>
        <Cell label="Opens from">
          <SegmentedControl options={ORIGINS} value={k.from} onChange={(v) => setKnobs({ from: v })} label="Opens from" size="small" testID="wa-from" isDisabled={!(k.kind === "top" || k.kind === "stretch" || k.kind === "dock")} />
        </Cell>
        <Cell label="Speed">
          <SegmentedControl options={SLOWS} value={String(k.slow)} onChange={(v) => setKnobs({ slow: Number(v) })} label="Speed" size="small" testID="wa-slow" />
        </Cell>
      </Strip>
      <Desk testID="wa-desktop" style={{ w: DESK_W, h: DESK_H }}>
        <DesktopBar app={showing ? "files" : "messages"} />
        <Area role="none" style={{ abs: [0, MENU_H], w: DESK_W, h: AREA_H }}>
          <DesktopBack wallpaper={k.wallpaper} chrome={k.chrome} isActive={!showing} />
          {k.dim ? <Dim style={{ abs: [0, 0], w: DESK_W, h: AREA_H, opacity: showing && mounted ? 0.18 : 0 }} spring={clampSpring(springs.fade ?? springs.travel ?? springs.zoom)} /> : null}
          {mounted ? (
            <AnimatedWindow pose={pose} sy={sy} opacity={stepped ?? pose.opacity} springs={springs} perspective={settings.perspective} hasGlass={k.chrome === "material"}>
              <FilesWindow wallpaper={k.wallpaper} chrome={k.chrome} onClose={closeIt} />
            </AnimatedWindow>
          ) : null}
          <DesktopDock wallpaper={k.wallpaper} onOpen={openIt} />
        </Area>
      </Desk>
      <Strip>
        <Cell label="Hold a point">
          <Switch isChecked={k.hold !== null} onChange={(v) => setKnobs({ hold: v ? 0.5 : null })} label="Hold a point" size="small" testID="wa-hold-on" />
          <SegmentedControl options={SIDES} value={k.holdSide} onChange={(v) => setKnobs({ holdSide: v })} label="Hold which" size="small" testID="wa-hold-side" />
          <Point>
            <Slider value={k.hold ?? 0} min={0} max={1} step={0.01} label="Point of the animation" size="small" onChange={(v) => setKnobs({ hold: v })} testID="wa-hold" />
          </Point>
          <RowValue>{k.hold === null ? "" : k.hold.toFixed(2)}</RowValue>
        </Cell>
        <Cell label="Close midway">
          <Switch isChecked={k.turnBack} onChange={(v) => setKnobs({ turnBack: v })} label="Close halfway through an opening" size="small" testID="wa-turn-back" />
        </Cell>
        <Cell label="Reduce motion">
          <Switch isChecked={k.reduce} onChange={(v) => setKnobs({ reduce: v })} label="Reduce motion" size="small" testID="wa-reduce" />
        </Cell>
        <Cell label="Dim behind">
          <Switch isChecked={k.dim} onChange={(v) => setKnobs({ dim: v })} label="Dim what is behind while open" size="small" testID="wa-dim" />
        </Cell>
        <Cell label="Chrome">
          <SegmentedControl options={[...CHROMES]} value={k.chrome} onChange={(v) => setKnobs({ chrome: v })} label="Chrome" size="small" testID="wa-chrome" />
        </Cell>
        <Cell label="Wallpaper">
          <SegmentedControl options={WALLPAPERS} value={k.wallpaper} onChange={(v) => setKnobs({ wallpaper: v })} label="Wallpaper" size="small" testID="wa-wallpaper" />
        </Cell>
      </Strip>
      <Notes style={{ w: DESK_W }}>
        <Note>{kindNote}</Note>
        {geometryLine ? <Note testID="wa-geometry">{geometryLine}</Note> : null}
      </Notes>
      {settings.kind === "none" ? null : (
        <Panels testID="wa-opacity">
          {SIDES.map(({ value: dir }) => (
            <SideControls key={dir} dir={dir} side={dir === "open" ? settings.open : settings.close} kind={settings.kind} perspective={k.perspective} onChange={(s) => setKnobs(dir === "open" ? { open: s } : { close: s })} />
          ))}
          {SIDES.map(({ value: dir }) => {
            const fade = (dir === "open" ? settings.openFade : settings.closeFade) ?? defaultFade(settings, dir, GEOMETRY);
            const atOne = plan({ ...settings, slow: 1 }, dir, GEOMETRY);
            const key = dir === "open" ? "openFade" : "closeFade";
            return (
              <OpacityControls key={dir} direction={dir} fade={fade} plan={atOne} movement={(dir === "open" ? settings.open : settings.close).duration}
                width={OPACITY_PLOT_W} heldAt={k.hold !== null && k.holdSide === dir ? k.hold * scrubSpan(atOne) : undefined}
                onChange={(f) => setKnobs({ [key]: f })} onReset={() => setKnobs({ [key]: null })} />
            );
          })}
        </Panels>
      )}
      <SettingsLine testID="wa-settings" style={{ w: DESK_W }}>{describe(settings, GEOMETRY)}</SettingsLine>
    </Layout>
  );
}, { group: GROUP, size: [DESK_W + 48, 1500], padding: 24, db: MESSAGES, now: NOW });
