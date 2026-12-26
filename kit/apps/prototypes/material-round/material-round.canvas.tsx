// The window's material, picked again (T1604): four choices beside each other, and one at a time on a
// whole screen. The canvas now shows what the desktop shows (T490: a window's own shadow is no longer
// painted under it), so the look the owner chose in T061 has to be chosen again.
//
// Texts are in the grays proposed in T862, not in the library's of today: two grays, and on the
// see-through material a stronger second one in dark. The held entries are the same two over every
// wallpaper, for pictures.
import { entry } from "@rouge-kit/canvas";
import { MaterialFour } from "./materialFour.tsx";
import { MaterialScreen, SCREEN_H, SCREEN_W } from "./materialScreen.tsx";

//
// Constants.
//

const FOUR = { group: "Lab/Materials", size: [1488, 1052] as [number, number], padding: 24 };
const SCREEN = { group: "Lab/Materials", size: [SCREEN_W + 48, SCREEN_H + 108] as [number, number], padding: 24 };

//
// Entries.
//

export const FourChoices = entry("Material: four choices", () => <MaterialFour />, FOUR);
export const OneScreen = entry("Material: on the whole screen", () => <MaterialScreen />, SCREEN);

export const FourCold = entry("Material, held: four over cold", () => <MaterialFour initialWallpaper="cold" />, FOUR);
export const FourVivid = entry("Material, held: four over vivid", () => <MaterialFour initialWallpaper="vivid" />, FOUR);
export const FourGray = entry("Material, held: four over gray", () => <MaterialFour initialWallpaper="gray" />, FOUR);
export const FourNight = entry("Material, held: four over night", () => <MaterialFour initialWallpaper="night" />, FOUR);
export const FourBright = entry("Material, held: four over bright", () => <MaterialFour initialWallpaper="bright" />, FOUR);
export const ScreenSeen = entry("Material, held: as you saw it, whole", () => <MaterialScreen initialMaterial="seen" />, SCREEN);
export const ScreenBetween = entry("Material, held: in between, whole", () => <MaterialScreen initialMaterial="between" />, SCREEN);
export const ScreenSolid = entry("Material, held: more solid, whole", () => <MaterialScreen initialMaterial="solid" />, SCREEN);
