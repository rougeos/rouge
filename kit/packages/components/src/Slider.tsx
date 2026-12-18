// Slider: a value between a minimum and a maximum, continuous or with tick marks.
//
// Not in the reference (inventory.md); ours, drawn in the controls' language and behaving as a
// classic macOS slider (NSSlider):
//   - A 4 pt track (fill-3), filled with the accent from its start to the knob; with tick marks
//     there is no fill, as on macOS. A round white knob (bg-knob), its side the scale's box
//     plus 4 (16, 18 and 20 pt in 20, 24 and 28), centred in the control's height. In light it
//     has a 0.5 pt edge at black 14% and a 1 pt drop, as macOS draws it: it sits on the window,
//     where the switch's thumb sits on its track. In dark, shadow-sm, as the thumb. Pressed (held by the pointer), the knob greys to #e6e6e6, as macOS's does.
//   - Tick marks: 1 x 4 pt, fill-5, 2 pt below the knob, under each place the knob's centre can
//     stop; the control is 6 pt taller with them. `ticksOnly` makes the knob stop only there.
//   - Pointer: a press on the knob grabs it where it was taken (no jump); a press on the track
//     moves the knob there at once and goes on dragging. Escape or a lost window gives the value
//     back. `onChange` follows the drag; `onChangeEnd` comes on release and after each key.
//   - Keyboard (focus on the knob, ring on the knob): the arrows move one step (Left and Down
//     toward the minimum; mirrored right to left by the renderer), Page Up and Page Down ten,
//     Home and End to the ends. A step is `step`, or the distance between ticks with
//     `ticksOnly`, or a hundredth of the range.
//   - Nothing changes on hover (D63). Disabled: the whole control at the disabled opacity, no
//     focus, no input.
// Every value above is ours and a proposal for the owner to judge in the canvas.
//
// Reading direction (D75): the pointer arrives measured from the start edge (the core's `track`
// event), and the renderer mirrors the arrow keys. The knob, the fill and the ticks are placed
// with the core's `abs` and `ml`, which are left-to-right names today, as `pl` and `pr` are
// (scale.ts); they follow when right to left is mapped (Q86).
//
// Structure: a transparent catcher on top of the whole control takes every press (on the knob
// as well), so a drag starting on the knob reaches the same handler as one on the track; the
// knob below it takes keyboard focus (Tab) and paints its own ring. A click does not focus the
// knob, as on macOS without full keyboard access.
import { useId, useRef, useState } from "react";
import { tiwi } from "@rouge-kit/style";
import type { AdjustEvent, TrackEvent } from "@rouge-kit/react";
import { useForced, type ForcedState } from "./preview.tsx";
import { useMetrics, type ControlSize } from "./scale.ts";
import { useControlled } from "./useControlled.ts";

/** The track's thickness (pt). */
const TRACK = 4;
/** Tick marks: length, width and gap below the knob (pt). */
const TICK = { len: 4, w: 1, gap: 2 };

const Root = tiwi.view`relative w-full min-w-16 shrink-0 disabled:opacity-disabled`;
const Track = tiwi.view`absolute flex flex-row rounded-full corner-continuous bg-fill-3`;
const Cap = tiwi.view`absolute rounded-full corner-continuous bg-accent`;
const Travel = tiwi.view`absolute`;
const Fill = tiwi.view`absolute bg-accent`;
const Tick = tiwi.view`absolute bg-fill-5`;
const Catcher = tiwi.view`absolute`;
const Knob = tiwi.view`
  absolute rounded-full corner-continuous bg-knob active:bg-[#e6e6e6]
  shadow-[0_0_0_0.5px_rgb(0_0_0/0.14),0_1px_2px_rgb(0_0_0/0.16)] dark:shadow-sm
  focus-visible:ring-2 ring-focus-ring
`;

export interface SliderProps {
  value?: number;
  defaultValue?: number;
  /** Follows the value while it changes (each step of a drag, each key). */
  onChange?: (value: number) => void;
  /** The value settled: on release, and after each key. */
  onChangeEnd?: (value: number) => void;
  min?: number;
  max?: number;
  /** Values are multiples of this from `min`. */
  step?: number;
  /** Tick marks under the track, at this many places (two or more), the ends included. */
  ticks?: number;
  /** The knob stops only at the tick marks. */
  ticksOnly?: boolean;
  /** The accessible name (a visible label beside the slider names it as well). */
  label: string;
  disabled?: boolean;
  /** The control scale (scale.ts): the control's height and the knob's size. */
  size?: ControlSize;
  testID?: string;
  /** Previews only: paint the knob pressed or keyboard-focused. */
  forceState?: ForcedState[];
  /** A trial, not the default (T135, docs/drags.md; the owner decides, D70): the knob and the
   *  fill follow the pointer on the interface thread, in the frame of each input, and this code
   *  still sets the value. */
  follow?: boolean;
}

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));

export function Slider({
  value, defaultValue, onChange, onChangeEnd, min = 0, max = 1, step, ticks, ticksOnly,
  label, disabled, size = "regular", testID, forceState, follow,
}: SliderProps) {
  const m = useMetrics(size);
  const forced = useForced(forceState);
  const [v, set] = useControlled(value, defaultValue ?? min, onChange);
  const [held, setHeld] = useState(false);
  const drag = useRef({ grab: 0, from: 0 });
  // Following (`follow`): the catcher is the knob's handle, and the knob publishes the travel it
  // has drawn ahead of this code (`travel`), which the fill's width adds. The control's width,
  // learned from its first drag, turns steps into points.
  const uid = useId();
  const handle = testID ? `${testID}-track` : `slider${uid}`;
  const travelName = `${handle}-ahead`;
  const [width, setWidth] = useState<number | null>(null);

  const span = max - min || 1;
  const tickCount = ticks && ticks >= 2 ? Math.round(ticks) : 0;
  const grid = ticksOnly && tickCount ? span / (tickCount - 1) : step;
  const snap = (x: number) => clamp(grid ? min + Math.round((x - min) / grid) * grid : x, min, max);
  const t = (clamp(v, min, max) - min) / span;

  const knob = m.box + 4;
  const h = m.height;
  const rootH = tickCount ? h + 6 : h;
  const trackTop = (h - TRACK) / 2;
  const knobTop = (h - knob) / 2;

  const change = (n: number) => { if (n !== v) set(n); };
  const onTrack = (e: TrackEvent) => {
    const x = e.x;
    if (follow && e.w !== width) setWidth(e.w);
    const travel = Math.max(1, e.w - knob);
    const at = (px: number) => snap(min + clamp((px - knob / 2) / travel, 0, 1) * span);
    if (e.phase === "down") {
      const centre = knob / 2 + t * travel;
      drag.current = { grab: Math.abs(x - centre) <= knob / 2 ? x - centre : 0, from: v };
      setHeld(true);
      change(at(x - drag.current.grab));
    } else if (e.phase === "move") {
      change(at(x - drag.current.grab));
    } else {
      setHeld(false);
      if (e.canceled) { change(drag.current.from); return; }
      onChangeEnd?.(at(x - drag.current.grab));
    }
  };
  const onAdjust = (e: AdjustEvent) => {
    let n = v;
    if (e.limit) n = e.limit === "min" ? min : max;
    else if (e.value != null) n = snap(e.value);
    else if (e.step) n = snap(v + e.step * (grid ?? span / 100));
    change(n);
    onChangeEnd?.(n);
  };

  const knobForce = held ? ["press" as const, ...(forced.forceState ?? []).filter((s) => s !== "press")] : forced.forceState;
  if (follow) {
    // The knob in a parent as wide as the control, placed so that it stays inside it (its left
    // edge at t of the width less the knob), and so that `within: "parent"` is its travel.
    const travel = width == null ? null : Math.max(1, width - knob);
    const fill = travel == null ? null : t * travel;
    const knobFollow = {
      handle, axes: "x" as const, within: "parent" as const, grab: "center" as const, value: travelName,
      ...(grid && travel != null ? { step: (grid / span) * travel } : {}),
    };
    return (
      <Root style={{ h: rootH }} disabled={disabled} testID={testID} role="none">
        <Track style={{ abs: [0, trackTop, 0, null], h: TRACK }} role="none">
          {tickCount ? null : (
            <>
              <Cap style={{ abs: [0, 0], w: knob, h: TRACK }} role="none" />
              <Travel style={{ abs: [knob / 2, 0, knob / 2, null], h: TRACK }} role="none">
                {fill == null
                  ? <Fill style={{ abs: [0, 0], w: `${t * 100}%`, h: TRACK }} role="none" testID={testID && `${testID}-fill`} />
                  : <Fill style={{ abs: [0, 0], w: fill, h: TRACK }} role="none" testID={testID && `${testID}-fill`}
                      bind={[{ p: "w", src: travelName, i: [0, 1], o: [fill, fill + 1], extend: true }]} />}
              </Travel>
            </>
          )}
        </Track>
        {tickCount ? (
          <Travel style={{ abs: [knob / 2, knobTop + knob + TICK.gap, knob / 2, null], h: TICK.len }} role="none">
            {Array.from({ length: tickCount }, (_, i) => (
              <Tick key={i} style={{ abs: [`${(i / (tickCount - 1)) * 100}%`, 0], ml: -TICK.w / 2, w: TICK.w, h: TICK.len }} role="none" />
            ))}
          </Travel>
        ) : null}
        <Travel style={{ abs: [0, knobTop, 0, null], h: knob }} role="none">
          <Knob
            style={{ abs: [`${t * 100}%`, 0], ml: -t * knob, w: knob, h: knob }}
            follow={disabled ? undefined : knobFollow}
            role="slider"
            aria-label={label}
            range={{ v, min, max, ...(grid ? { step: grid } : {}) }}
            onAdjust={disabled ? undefined : onAdjust}
            disabled={disabled}
            forceState={knobForce}
            testID={testID && `${testID}-knob`}
          />
        </Travel>
        {disabled ? null : <Catcher style={{ abs: [0, 0, 0, 0] }} onTrack={onTrack} role="none" testID={handle} />}
      </Root>
    );
  }
  return (
    <Root
      style={{ h: rootH }}
      disabled={disabled}
      testID={testID}
      role="none"
    >
      <Track style={{ abs: [0, trackTop, 0, null], h: TRACK }} role="none">
        {tickCount ? null : (
          <>
            <Cap style={{ abs: [0, 0], w: knob, h: TRACK }} role="none" />
            <Travel style={{ abs: [knob / 2, 0, knob / 2, null], h: TRACK }} role="none">
              <Fill style={{ abs: [0, 0], w: `${t * 100}%`, h: TRACK }} role="none" />
            </Travel>
          </>
        )}
      </Track>
      {tickCount ? (
        <Travel style={{ abs: [knob / 2, knobTop + knob + TICK.gap, knob / 2, null], h: TICK.len }} role="none">
          {Array.from({ length: tickCount }, (_, i) => (
            <Tick key={i} style={{ abs: [`${(i / (tickCount - 1)) * 100}%`, 0], ml: -TICK.w / 2, w: TICK.w, h: TICK.len }} role="none" />
          ))}
        </Travel>
      ) : null}
      <Travel style={{ abs: [knob / 2, knobTop, knob / 2, null], h: knob }} role="none">
        <Knob
          style={{ abs: [`${t * 100}%`, 0], ml: -knob / 2, w: knob, h: knob }}
          role="slider"
          aria-label={label}
          range={{ v, min, max, ...(grid ? { step: grid } : {}) }}
          onAdjust={disabled ? undefined : onAdjust}
          disabled={disabled}
          forceState={knobForce}
          testID={testID && `${testID}-knob`}
        />
      </Travel>
      {disabled ? null : <Catcher style={{ abs: [0, 0, 0, 0] }} onTrack={onTrack} role="none" />}
    </Root>
  );
}
