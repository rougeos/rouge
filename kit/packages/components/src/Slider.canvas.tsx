// Slider: continuous and with tick marks, every state and size.
import { entry, variants } from "@rouge-kit/canvas";
import { Slider } from "./Slider.tsx";
import { Preview, type ForcedState } from "./preview.tsx";
import { CONTROL_SIZES } from "./scale.ts";

const states: Record<string, { forceState?: ForcedState[]; disabled?: boolean }> = {
  Rest: {},
  Pressed: { forceState: ["press"] },
  Focus: { forceState: ["focus"] },
  Disabled: { disabled: true },
};

const kinds = {
  Continuous: { defaultValue: 0.4 },
  Start: { defaultValue: 0 },
  End: { defaultValue: 1 },
  "Ticks (5)": { min: 0, max: 100, defaultValue: 50, ticks: 5, ticksOnly: true },
  "Ticks (11)": { min: 0, max: 10, defaultValue: 3, ticks: 11, ticksOnly: true },
};

export const Sliders = entry("Slider", () => (
  <Preview>
    {variants(
      kinds,
      states,
      (k, s) => <Slider label="Volume" {...k} {...s} />,
      { columnWidth: 160 },
    )}
    <text className="text-xs text-tertiary whitespace-normal mt-4 w-[640px]">Ours (the reference has no slider), after classic macOS: a 4 pt fill-3 track filled with the accent up to the knob (no fill with tick marks); a white knob (in light a 0.5 pt edge at black 14% and a 1 pt drop; in dark shadow-sm), the scale's box plus 4 pt; tick marks 1 x 4 pt in fill-5, 2 pt below the knob. Pressed: the knob greys to #e6e6e6. A press on the track moves the knob there; a press on the knob grabs it. Arrows step, Page keys ten steps, Home and End go to the ends; the focus ring is on the knob.</text>
  </Preview>
), { group: "Components/Slider", size: "content" });

export const SliderSizes = entry("Slider sizes", () => (
  <Preview>
    {variants(
      Object.fromEntries(CONTROL_SIZES.map((s) => [s[0].toUpperCase() + s.slice(1), s])),
      { Continuous: {}, Ticks: { ticks: 5, ticksOnly: true, max: 4, defaultValue: 2 }, Focus: { forceState: ["focus"] as ForcedState[] } },
      (size, k) => <Slider label="Size" size={size} defaultValue={0.6} {...k} />,
      { columnWidth: 180 },
    )}
    <text className="text-xs text-tertiary whitespace-normal mt-4 w-[560px]">Small, regular and large: 20, 24 and 28 pt tall (26, 30 and 34 with tick marks); knobs of 16, 18 and 20 pt.</text>
  </Preview>
), { group: "Components/Slider", size: "content" });

/** For the behaviour checks: a continuous slider, a stepped one and one with ticks only. */
export const SliderBehaviour = entry("Slider: behaviour", () => (
  <view className="flex flex-col gap-4 w-[240px]">
    <Slider label="Continuous" testID="slider-c" defaultValue={0.5} />
    <Slider label="Stepped" testID="slider-s" min={0} max={100} step={1} defaultValue={50} />
    <Slider label="Ticks" testID="slider-t" min={0} max={4} ticks={5} ticksOnly defaultValue={2} />
    <Slider label="Off" testID="slider-d" defaultValue={0.3} disabled />
  </view>
), { group: "Components/Slider", size: "content" });
