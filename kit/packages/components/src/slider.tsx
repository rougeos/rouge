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
//     stop; the control is 6 pt taller with them. `shouldSnapToTicks` makes the knob stop only
//     there.
//   - Pointer: a press on the knob grabs it where it was taken (no jump); a press on the track
//     moves the knob there at once and goes on dragging. Escape or a lost window gives the value
//     back. `onChange` follows the drag; `onChangeEnd` comes on release and after each key.
//   - Two fingers on a trackpad (`isSwipeable`, as the volume in macOS's menu bar; not every
//     slider, so that a long form's sliders never take a scroll): a sideways swipe over the slider
//     moves the value by the fingers' travel, as a drag of the knob would, from where it was
//     (docs/scrolling.md, "A swipe along a control"). The knob is not shown pressed.
//   - Keyboard (focus on the knob, ring on the knob): the arrows move one step (Left and Down
//     toward the minimum; mirrored right to left by the renderer), Page Up and Page Down ten,
//     Home and End to the ends. A step is `step`, or the distance between ticks with
//     `shouldSnapToTicks`, or a hundredth of the range.
//   - A value that the app changes (a volume key, another program) or that a key on the knob
//     changes glides there, knob and fill together, on the motion of a changed state
//     (`motion-state`); a run of changes goes on from where they are drawn. Held by the pointer
//     they follow the hand at once, and neither the release nor a press on the track glides.
//   - Nothing changes on hover (D63). Disabled: the whole control at the disabled opacity, no
//     focus, no input.
// Every value above is ours and a proposal for the owner to judge in the canvas.
//
// Reading direction (D75): the pointer arrives measured from the start edge (the core's `track`
// event), and the renderer mirrors the arrow keys. The knob, the fill and the ticks are placed
// with the core's `abs` and `ml`, which are left-to-right names today, as `pl` and `pr` are
// (scale.ts); they follow when right to left is mapped (Q86).
//
// Structure: the knob is a Draggable whose handle is a transparent catcher on top of the whole
// control, which takes every press, on the knob as well as on the track; the knob below it takes
// keyboard focus (Tab) and paints its own ring. A click does not focus the knob, as on macOS
// without full keyboard access. The interface thread draws the knob at the pointer in the frame of
// each input, and the fill with it, through the value the knob drives (docs/drags.md).
import { useEffect, useId, useRef, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { axis, step as stepOf, within, type AdjustEvent, type DragEvent, type HostNode, type SwipeEvent } from "@rouge-kit/react";
import { Draggable } from "./draggable.tsx";
import { useForced, type ForcedState } from "./preview.tsx";
import { useMetrics, useControlSize, type ControlSize } from "./scale.ts";
import { useControlled } from "./useControlled.ts";
import { t, type Text } from "@rouge-kit/intl";

//
// Constants.
//

/** The track's thickness (pt). */
const TRACK = 4;
/** Tick marks: length, width and gap below the knob (pt). */
const TICK = { len: 4, w: 1, gap: 2 };

/** More than any slider is long (pt): see Fill. */
const REACH = 4096;

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));

//
// Props.
//

export interface SliderProps {
  /** The accessible name (a visible label beside the slider names it as well). */
  readonly label: Text;
  /** What a screen reader says for the value ("1:23 of 4:00"); without it, a percentage. */
  readonly valueText?: Text;
  readonly value?: number;
  readonly defaultValue?: number;
  readonly min?: number;
  readonly max?: number;
  /** Values are multiples of this from `min`. */
  readonly step?: number;
  /** Tick marks under the track, at this many places (two or more), the ends included. */
  readonly ticks?: number;
  /** The knob stops only at the tick marks. */
  readonly shouldSnapToTicks?: boolean;
  /** The control scale (scale.ts): the control's height and the knob's size. */
  readonly size?: ControlSize;
  readonly isDisabled?: boolean;
  /** The slider of a row that is itself the slider, with its name, its value and its keys (a
   *  menu's): the pointer works it, and the knob is no control of its own. */
  readonly isDrawnInRow?: boolean;
  /** Two fingers swiping sideways over it move the value (a volume, a brightness); up and down
   *  still scroll what is around it. */
  readonly isSwipeable?: boolean;
  /** Previews only: paint the knob pressed or keyboard-focused. */
  readonly forceState?: ForcedState[];
  readonly testID?: string;
  /** Follows the value while it changes (each step of a drag, each key). */
  readonly onChange?: (value: number) => void;
  /** The value settled: on release, and after each key. */
  readonly onChangeEnd?: (value: number) => void;
}

//
// Style.
//

const Layout = tiwi.view`
  relative
  w-full
  min-w-16
  shrink-0
  disabled:opacity-disabled
`;

const Track = tiwi.view`
  absolute
  flex
  flex-row
  rounded-full
  corner-continuous
  bg-fill-3
`;

const Cap = tiwi.view`
  absolute
  rounded-full
  corner-continuous
  bg-accent
`;

const Travel = tiwi.view`
  absolute
`;

// The fill is as wide as the app says (a share of the travel, FillRest) plus the distance the knob
// is drawn ahead of the app. A width can be bound to a value in points only, so the fill is what a
// spacer leaves of a row REACH longer than that share, and the spacer is REACH less the distance.
const FillClip = tiwi.view`
  absolute
  overflow-hidden
`;

const FillRest = tiwi.view`
  absolute

  ${{
    glides: `motion-state`,
  }}
`;

const FillRow = tiwi.view`
  absolute
  flex
  flex-row
`;

const Fill = tiwi.view`
  flex-1
  min-w-0
  bg-accent
`;

const FillSpacer = tiwi.view`
  shrink-0
`;

const Tick = tiwi.view`
  absolute
  bg-fill-5
`;

const Catcher = tiwi.view`
  absolute
  inset-0
`;

const Knob = tiwi(Draggable)`
  rounded-full
  corner-continuous
  bg-knob
  active:bg-[#e6e6e6]
  shadow-[0_0_0_0.5px_rgb(0_0_0/0.14),0_1px_2px_rgb(0_0_0/0.16)]
  dark:shadow-sm

  focus-visible:ring-2
  ring-focus-ring

  ${{
    glides: `motion-state`,
  }}
`;

//
// Component.
//

export const Slider: FC<SliderProps> = props => {
  const {
    label, valueText, value, defaultValue, min = 0, max = 1, step, ticks, shouldSnapToTicks, size: sizeGiven,
    isDisabled, isDrawnInRow, isSwipeable, forceState, testID, onChange, onChangeEnd,
  } = props;
  const m = useMetrics(useControlSize(sizeGiven));
  const forced = useForced(forceState);
  const [v, set] = useControlled(value, defaultValue ?? min, onChange);
  // "released" is the commit of a release: nothing of it glides. "swiped": the fingers have it.
  const [grip, setGrip] = useState<"free" | "held" | "swiped" | "released">("free");
  const isHeld = grip === "held";
  const isGliding = grip === "free";
  useEffect(() => {
    if (grip === "released") {
      setGrip("free");
    }
  }, [grip]);
  const catcher = useRef<HostNode>(null);
  // The value at the press, which a drag taken away gives back.
  const from = useRef(v);
  // Where a swipe's travel is counted from: the value as it began, moved along while the fingers
  // are past an end.
  const swipedFrom = useRef(v);
  const ahead = `slider${useId()}-ahead`;

  const span = max - min || 1;
  const tickCount = ticks && ticks >= 2 ? Math.round(ticks) : 0;
  const grid = shouldSnapToTicks && tickCount ? span / (tickCount - 1) : step;
  const snap = (x: number) => clamp(grid ? min + Math.round((x - min) / grid) * grid : x, min, max);
  const share = (clamp(v, min, max) - min) / span;
  const percent = Math.round(share * 100);

  const knob = m.box + 4;
  const h = m.height;
  const rootH = tickCount ? h + 6 : h;
  const trackTop = (h - TRACK) / 2;
  const knobTop = (h - knob) / 2;

  const change = (n: number) => {
    if (n !== v) {
      set(n);
    }
  };
  const onDrag = (e: DragEvent) => {
    // The knob's place, as a share of its travel. Where it has not moved, the value as it was.
    const [x] = e.placed, travel = Math.max(1, e.room[0]);
    const n = Math.abs(x - share * travel) < 0.01 ? v : snap(min + (x / travel) * span);
    if (e.phase === "down") {
      from.current = v;
      setGrip("held");
      change(n);
    } else if (e.phase === "move") {
      change(n);
    } else {
      setGrip("released");
      if (e.isCanceled) {
        change(from.current);
        return;
      }
      change(n);
      onChangeEnd?.(n);
    }
  };
  // The knob's travel is the control's width less the knob.
  const onSwipe = (e: SwipeEvent) => {
    if (e.phase === "down") {
      swipedFrom.current = v;
    }
    const at = swipedFrom.current + (e.dx / Math.max(1, e.w - knob)) * span;
    const held = clamp(at, min, max);
    // Nothing shows how far past an end the fingers are, so turning back moves at once.
    swipedFrom.current += held - at;
    const n = snap(held);
    setGrip(e.phase === "up" ? "released" : "swiped");
    change(n);
    if (e.phase === "up") {
      onChangeEnd?.(n);
    }
  };
  const onAdjust = (e: AdjustEvent) => {
    let n = v;
    if (e.limit) {
      n = e.limit === "min" ? min : max;
    } else if (e.value != null) {
      n = snap(e.value);
    } else if (e.step) {
      n = snap(v + e.step * (grid ?? span / 100));
    }
    change(n);
    onChangeEnd?.(n);
  };

  const knobForce = isHeld ? ["press" as const, ...(forced.forceState ?? []).filter((s) => s !== "press")] : forced.forceState;
  return (
    <Layout style={{ h: rootH }} disabled={isDisabled} testID={testID} role="none">
      <Track style={{ abs: [0, trackTop, 0, null], h: TRACK }} role="none">
        {tickCount ? undefined : (
          <>
            <Cap style={{ abs: [0, 0], w: knob, h: TRACK }} role="none" />
            <FillClip style={{ abs: [knob / 2, 0, knob / 2, null], h: TRACK }} role="none">
              <FillRest $glides={isGliding} style={{ abs: [0, 0], w: `${share * 100}%`, h: TRACK }} role="none">
                <FillRow style={{ abs: [0, 0, -REACH, null], h: TRACK }} role="none">
                  <Fill role="none" testID={testID && `${testID}-fill`} />
                  <FillSpacer style={{ w: REACH }} role="none"
                    bind={isDisabled ? undefined : [{ p: "w", src: ahead, i: [0, 1], o: [REACH, REACH - 1], extend: true }]} />
                </FillRow>
              </FillRest>
            </FillClip>
          </>
        )}
      </Track>
      {tickCount ? (
        <Travel style={{ abs: [knob / 2, knobTop + knob + TICK.gap, knob / 2, null], h: TICK.len }} role="none">
          {Array.from({ length: tickCount }, (_, i) => (
            <Tick key={i} style={{ abs: [`${(i / (tickCount - 1)) * 100}%`, 0], ml: -TICK.w / 2, w: TICK.w, h: TICK.len }} role="none" />
          ))}
        </Travel>
      ) : undefined}
      {/* As wide as the control, so that the knob's travel is the room in it: the knob is that share
          of the width from the start, less that share of its own. */}
      <Travel style={{ abs: [0, knobTop, 0, null], h: knob }} role="none">
        <Knob
          $glides={isGliding}
          label={isDrawnInRow ? undefined : label}
          role={isDrawnInRow ? "none" : "slider"}
          place={[`${share * 100}%`, 0]}
          handle={catcher}
          grab="center"
          constraints={[axis("x"), ...(grid ? [stepOf(`${(grid / span) * 100}%`)] : []), within("parent")]}
          drives={{ name: ahead, at: 0 }}
          range={isDrawnInRow ? undefined : { v, min, max, ...(grid ? { step: grid } : {}), text: String(valueText ?? t.string`${percent}%`) }}
          isDisabled={isDisabled}
          forceState={knobForce}
          style={{ ml: -share * knob, w: knob, h: knob }}
          testID={testID && `${testID}-knob`}
          onDrag={onDrag}
          onAdjust={isDrawnInRow ? undefined : onAdjust}
        />
      </Travel>
      {isDisabled ? undefined : <Catcher ref={catcher} role="none" onSwipe={isSwipeable ? onSwipe : undefined} />}
    </Layout>
  );
};
