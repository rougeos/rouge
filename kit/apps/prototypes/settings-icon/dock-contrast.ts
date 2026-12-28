// How far a color is from the dock's material (T2310): the lowest contrast over the six wallpapers,
// in one appearance. Worked out from the material's own recipe, so the page's figures follow it.
import { contrast } from "@rouge-kit/components";
import { STRENGTH, WALLPAPERS, WALLPAPER_IDS, materialOver, windowSample } from "../materials/wallpaper-tint.ts";

//
// Constants.
//

const SCREEN = [800, 96] as const;

/** The dock's color over each wallpaper, whose mean stands for what is behind the dock. */
const GROUNDS = WALLPAPER_IDS.map(id => {
  const mean = windowSample(WALLPAPERS[id], SCREEN, "whole", [0, 0, ...SCREEN])!;
  return { light: materialOver(mean, STRENGTH.strong, mean, false), dark: materialOver(mean, STRENGTH.strong, mean, true) };
});

//
// Functions.
//

export const dockContrast = (color: string, appearance: "light" | "dark") => Math.min(...GROUNDS.map(ground => contrast(color, ground[appearance])));
