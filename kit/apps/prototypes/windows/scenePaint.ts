// The wallpaper of the window animations' desktop, and what it gives the windows and the dock
// (T1116): the tint as the owner settled it (T612: the whole picture's color, strong, on the chrome),
// over the material or opaque.
import { AREA_H } from "../dock/dock-geometry.ts";
import { INITIAL_TINT } from "../materials/tint-switches.ts";
import { STRENGTH, WALLPAPERS, chromeStyle, windowSample, type TintChrome, type Wallpaper, type WallpaperId } from "../materials/wallpaper-tint.ts";
import { DESK_W, PLAIN_WALLPAPER } from "./layout.ts";

export type SceneWallpaper = WallpaperId | "plain";

export const sceneWallpaper = (id: SceneWallpaper): Wallpaper => (id === "plain" ? PLAIN_WALLPAPER : WALLPAPERS[id]);

export const scenePaint = (id: SceneWallpaper, chrome: TintChrome) =>
  chromeStyle(chrome, windowSample(sceneWallpaper(id), [DESK_W, AREA_H], INITIAL_TINT.source, [0, 0, DESK_W, AREA_H]), STRENGTH[INITIAL_TINT.strength]);
