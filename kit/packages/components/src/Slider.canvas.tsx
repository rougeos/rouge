// Slider: continuous and with tick marks, every state and size.
import { useState, type ReactNode } from "react";
import { entry, knob, useKnobs, variants } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Slider } from "./slider.tsx";
import { Preview, type ForcedState } from "./preview.tsx";
import { CONTROL_SIZES } from "./scale.ts";


//
// Constants.
//

const states: Record<string, { forceState?: ForcedState[]; isDisabled?: boolean }> = {
  Rest: {},
  Pressed: { forceState: ["press"] },
  Focus: { forceState: ["focus"] },
  Disabled: { isDisabled: true },
};

const kinds: Record<string, { defaultValue: number; min?: number; max?: number; ticks?: number; shouldSnapToTicks?: boolean }> = {
  Continuous: { defaultValue: 0.4 },
  Start: { defaultValue: 0 },
  End: { defaultValue: 1 },
  "Ticks (5)": { min: 0, max: 100, defaultValue: 50, ticks: 5, shouldSnapToTicks: true },
  "Ticks (11)": { min: 0, max: 10, defaultValue: 3, ticks: 11, shouldSnapToTicks: true },
};

const SIZE_KINDS: Record<string, { defaultValue?: number; ticks?: number; shouldSnapToTicks?: boolean; max?: number; forceState?: ForcedState[] }> = {
  Continuous: {},
  Ticks: { ticks: 5, shouldSnapToTicks: true, max: 4, defaultValue: 2 },
  Focus: { forceState: ["focus"] },
};

//
// Style.
//

const WideNote = tiwi.text`
  text-xs
  text-tertiary
  whitespace-normal
  mt-4
  w-[640px]
`;

const SizesNote = tiwi.text`
  text-xs
  text-tertiary
  whitespace-normal
  mt-4
  w-[560px]
`;

const Behaviours = tiwi.view`
  flex
  flex-col
  gap-4
  w-[240px]
`;

const FollowStack = tiwi.view`
  flex
  flex-col
  gap-4
  p-4
`;

const FollowRow = tiwi.view`
  flex
  flex-row
  items-center
  gap-3
`;

const FollowLabel = tiwi.text`
  text-xs
  text-secondary
  w-[150px]
`;

const FollowSlot = tiwi.view`
  w-[260px]
`;

const FollowNote = tiwi.text`
  text-xs
  text-tertiary
  whitespace-normal
  w-[440px]
`;

//
// Entries.
//

export const Sliders = entry("Slider", () => (
  <Preview>
    {variants(
      kinds,
      states,
      (k, s) => <Slider label="Volume" defaultValue={k.defaultValue} min={k.min} max={k.max} ticks={k.ticks} shouldSnapToTicks={k.shouldSnapToTicks} forceState={s.forceState} isDisabled={s.isDisabled} />,
      { columnWidth: 160 },
    )}
    <WideNote>Ours (the reference has no slider), after classic macOS: a 4 pt fill-3 track filled with the accent up to the knob (no fill with tick marks); a white knob (in light a 0.5 pt edge at black 14% and a 1 pt drop; in dark shadow-sm), the scale's box plus 4 pt; tick marks 1 x 4 pt in fill-5, 2 pt below the knob. Pressed: the knob grays to #e6e6e6. A press on the track moves the knob there; a press on the knob grabs it. Arrows step, Page keys ten steps, Home and End go to the ends; the focus ring is on the knob.</WideNote>
  </Preview>
), { group: "Components/Slider", size: "content" });

export const SliderSizes = entry("Slider sizes", () => (
  <Preview>
    {variants(
      Object.fromEntries(CONTROL_SIZES.map((s) => [s[0].toUpperCase() + s.slice(1), s])),
      SIZE_KINDS,
      (size, k) => <Slider label="Size" size={size} defaultValue={k.defaultValue ?? 0.6} ticks={k.ticks} shouldSnapToTicks={k.shouldSnapToTicks} max={k.max} forceState={k.forceState} />,
      { columnWidth: 180 },
    )}
    <SizesNote>Small, regular and large: 20, 24 and 28 pt tall (26, 30 and 34 with tick marks); knobs of 16, 18 and 20 pt.</SizesNote>
  </Preview>
), { group: "Components/Slider", size: "content" });

/** For the behaviour checks: a continuous slider, a stepped one and one with ticks only. */
export const SliderBehaviour = entry("Slider: behavior", () => (
  <Behaviours>
    <Slider label="Continuous" testID="slider-c" defaultValue={0.5} />
    <Slider label="Stepped" testID="slider-s" min={0} max={100} step={1} defaultValue={50} />
    <Slider label="Ticks" testID="slider-t" min={0} max={4} ticks={5} shouldSnapToTicks defaultValue={2} />
    <Slider label="Off" testID="slider-d" defaultValue={0.3} isDisabled />
  </Behaviours>
), { group: "Components/Slider", size: "content" });

/** The knob and the fill following the pointer on the interface thread (T135, docs/drags.md),
 *  against today's slider, which moves them when the app's commit comes back. A trial: not the
 *  component's default until the owner decides (D70). `Answer` holds the app's thread that long
 *  on each change, as a busy app would, to show the difference. */
export const SliderFollow = entry("Slider: follows the pointer / today", () => {
  const k = useKnobs({ answer: knob<number>(0, [0, 20, 40, 80]) });
  const busy = () => { const end = Date.now() + k.answer; while (Date.now() < end) { /* busy */ } };
  const [a, setA] = useState(0.4), [b, setB] = useState(0.4), [c, setC] = useState(50), [d, setD] = useState(50);
  const row = (label: string, el: ReactNode) => (
    <FollowRow><FollowLabel>{label}</FollowLabel><FollowSlot>{el}</FollowSlot></FollowRow>
  );
  return (
    <FollowStack>
      {row("Follows the pointer", <Slider label="Follows" testID="slider-follow" shouldFollowPointer value={a} onChange={(v) => { busy(); setA(v); }} />)}
      {row("Today", <Slider label="Today" testID="slider-today" value={b} onChange={(v) => { busy(); setB(v); }} />)}
      {row("Follows, steps of 10", <Slider label="Follows, steps" testID="slider-follow-step" shouldFollowPointer min={0} max={100} step={10} value={c} onChange={(v) => { busy(); setC(v); }} />)}
      {row("Today, steps of 10", <Slider label="Today, steps" testID="slider-today-step" min={0} max={100} step={10} value={d} onChange={(v) => { busy(); setD(v); }} />)}
      <FollowNote>The first slider of each pair draws its knob and fill where the pointer is, in the frame of each move; the app still sets the value, and where it disagrees its value wins. Answer adds that many milliseconds to each change, as a busy app would.</FollowNote>
    </FollowStack>
  );
}, { group: "Components/Slider", size: "content" });
