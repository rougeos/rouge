// Windows tinted by the wallpaper (T612): an exploration, for the canvas only, of the option macOS
// has (its "wallpaper tinting in windows"), so that the windows' chrome looks less grey. The note,
// with what macOS does from public sources, the contrast numbers and what each candidate would ask
// of the compositor and the framework, is docs/proposals/wallpaper-tint.md.
//
// "Choose" is the Materials desktop's two windows over six wallpapers, with the switches: where the
// tint comes from, how strong, which surfaces, and the material or opaque chrome. "The tones" is
// the opaque chrome's tone for each wallpaper and candidate, light and dark side by side, with the
// contrast of primary and secondary text on it. "Window edge: light, today and the double line" is
// dark's two lines tried in light, now with the outside one in black or in a gray.
import { entry } from "@rouge-kit/canvas";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";
import { DESKTOP_H, DESKTOP_W } from "./desktop.ts";
import { EdgeCompare } from "./edgeCompare.tsx";
import { TintDesktop } from "./tintDesktop.tsx";
import { TintTones } from "./tintTones.tsx";

//
// Constants.
//

const GROUP = "Lab/Materials";

//
// Entries.
//

export const WallpaperTintChoose = entry("Wallpaper tint: choose", () => <TintDesktop />,
  { group: GROUP, size: [DESKTOP_W + 48, DESKTOP_H + 48], padding: 24, db: `${FILES}\n${MESSAGES}`, now: NOW });

export const WallpaperTintTones = entry("Wallpaper tint: the tones", () => <TintTones />,
  { group: GROUP, size: [1320, 760], padding: 24 });

export const WindowEdgeLight = entry("Window edge: light, today and the double line", () => <EdgeCompare />,
  { group: GROUP, size: [1472, 1006], padding: 24, db: `${FILES}\n${MESSAGES}`, now: NOW });
