// The Materials desktop's state and sizes (materialsDesktop.tsx): its size, the window
// material's choices, and the switches a caller may hold.
import { useState } from "react";
import { CANDIDATES, MORE, material } from "./material.ts";
import { useLooks } from "./look-choices.ts";

export const DESKTOP_W = 1200, DESKTOP_H = 760;
export const MENU_H = 28;

export type WindowId = "files" | "messages";
export type Place = [number, number];

/** The windows' first places and sizes, for the screen corners' cases (corners.ts). */
export type WindowPlaces = Partial<Record<WindowId, { at: Place; w?: number; h?: number }>>;

/** The chrome's material, by the control's value: T061's candidates and T127's (material.ts). */
export type ChromeChoice = "today" | "a" | "b" | "c" | "d" | "e" | "f" | "g" | "h";
export const CHROME_CHOICES: { value: ChromeChoice; label: string }[] = [
  { value: "today", label: "Today" }, { value: "a", label: "A" }, { value: "b", label: "B" }, { value: "c", label: "C" },
  { value: "d", label: "D" }, { value: "e", label: "E" }, { value: "f", label: "F" }, { value: "g", label: "G" }, { value: "h", label: "H" },
];
export const CHROME_MATERIALS = [...CANDIDATES, ...MORE];
export function chromeMaterial(choice: ChromeChoice) {
  const c = CHROME_MATERIALS[CHROME_CHOICES.findIndex((x) => x.value === choice)]!;
  return material(c.base, c.opacity, c.radius, c.saturation);
}

/** The desktop's switches: the window material, the selection looks, and whether the windows
 *  follow the pointer on the interface thread (T135; true by default). */
export function useDesktopSwitches(initialChrome: ChromeChoice = "a") {
  const [chrome, setChrome] = useState<ChromeChoice>(initialChrome);
  const looks = useLooks();
  const [follow, setFollow] = useState(true);
  return { chrome, setChrome, looks, follow, setFollow };
}
export type DesktopSwitches = ReturnType<typeof useDesktopSwitches>;
