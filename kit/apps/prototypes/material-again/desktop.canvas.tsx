// T2753, the round: the window's material, another pass. The owner's entry is the first; the held
// ones are for pictures.
import { entry } from "@rouge-kit/canvas";
import { MaterialDesktop, SCREEN_H, SCREEN_W } from "./materialDesktop.tsx";
import { CHOICES, type WallpaperChoice } from "./choices.ts";

//
// Constants.
//

const OPTIONS = { group: "Lab/Materials", size: [SCREEN_W + 48, SCREEN_H + 126] as [number, number], padding: 24 };

//
// Entries.
//

export const Again = entry("Material: another pass", () => <MaterialDesktop />, OPTIONS);

const held = (id: typeof CHOICES[number]["id"], wallpaper: WallpaperChoice) =>
  entry(`Material, held: again ${id} over ${wallpaper}`, () => <MaterialDesktop initialChoice={id} initialWallpaper={wallpaper} />, OPTIONS);

export const ADefault = held("A", "default"), BDefault = held("B", "default"), CDefault = held("C", "default"), DDefault = held("D", "default");
export const AVivid = held("A", "vivid"), BVivid = held("B", "vivid"), CVivid = held("C", "vivid"), DVivid = held("D", "vivid");
export const ABright = held("A", "bright"), BBright = held("B", "bright"), CBright = held("C", "bright"), DBright = held("D", "bright");
export const ANight = held("A", "night"), BNight = held("B", "night"), CNight = held("C", "night"), DNight = held("D", "night");
