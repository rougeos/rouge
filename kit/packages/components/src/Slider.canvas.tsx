// Slider: continuous and with tick marks, every state and size.
import { entry, variants } from "@rouge-kit/canvas";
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
  text-secondary
  whitespace-normal
  mt-4
  w-[640px]
`;

const SizesNote = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
  mt-4
  w-[560px]
`;

const SwipePage = tiwi.scroll`
  w-[280px]
  h-[160px]
`;

const SwipeColumn = tiwi.view`
  flex
  flex-col
  gap-6
  w-[240px]
  p-4
  shrink-0
`;

const Behaviours = tiwi.view`
  flex
  flex-col
  gap-4
  w-[240px]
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

/** To try with a trackpad: two fingers sideways move the first slider and leave the second, and up
 *  and down scroll the box. */
export const SliderSwipe = entry("Slider: two fingers", () => (
  <SwipePage>
    <SwipeColumn>
      <Slider label="Swiped" testID="slider-swiped" defaultValue={0.5} isSwipeable />
      <Slider label="Not swiped" testID="slider-unswiped" defaultValue={0.5} />
      <Slider label="Swiped, stepped" min={0} max={10} step={1} defaultValue={5} isSwipeable />
      <Slider label="Swiped, off" defaultValue={0.3} isSwipeable isDisabled />
      <Slider label="Further down" defaultValue={0.7} isSwipeable />
      <Slider label="Last" defaultValue={0.2} />
    </SwipeColumn>
  </SwipePage>
), { group: "Components/Slider", size: "content" });
