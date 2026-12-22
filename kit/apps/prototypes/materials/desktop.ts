// The Materials desktop's state and sizes (materialsDesktop.tsx): its size, the window
// material's choices, and the switches a caller may hold.
import { useState } from "react";
import { MATERIAL } from "./material.ts";
import { useLooks } from "./look-choices.ts";

export const DESKTOP_W = 1200, DESKTOP_H = 760;
export const MENU_H = 28;

export type WindowId = "files" | "messages";
export type Place = [number, number];

/** The windows' first places and sizes, for the screen corners' cases (corners.ts). */
export type WindowPlaces = Partial<Record<WindowId, { at: Place; w?: number; h?: number }>>;

/** The windows' chrome: the material, over what is behind the window (as the compositor will
 *  draw it, T530), or opaque (the chrome tone, as a real window is drawn until then). */
export type ChromeChoice = "material" | "opaque";
export const CHROME_CHOICES: { value: ChromeChoice; label: string }[] = [
  { value: "material", label: "Material" }, { value: "opaque", label: "Opaque" },
];
export function chromeMaterial(choice: ChromeChoice) {
  return choice === "material" ? MATERIAL : undefined;
}

/** The desktop's switches: the window material, the selection looks, and whether the windows
 *  follow the pointer on the interface thread (T135; true by default). */
export function useDesktopSwitches(initialChrome: ChromeChoice = "material") {
  const [chrome, setChrome] = useState<ChromeChoice>(initialChrome);
  const looks = useLooks();
  const [follow, setFollow] = useState(true);
  return { chrome, setChrome, looks, follow, setFollow };
}
export type DesktopSwitches = ReturnType<typeof useDesktopSwitches>;
