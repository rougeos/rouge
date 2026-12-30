// The six wallpapers of T612 and the desktop's own gradient (desktop/compositor/src/wallpaper.rs,
// GRADIENT), which a computer shows until a picture is chosen: none of the six is like it.
import { WALLPAPERS, type Wallpaper } from "../materials/wallpaper-tint.ts";

//
// Constants.
//

// Three colors from corner to corner, on a 3 by 3 grid.
export const DEFAULT_WALLPAPER = { id: "warm", rows: [
  ["#3d4a5c", "#4c4a64", "#5b4a6b"],
  ["#4c4a64", "#5b4a6b", "#735a5e"],
  ["#5b4a6b", "#735a5e", "#8a6a52"],
] } satisfies Wallpaper;

export const MATCH_WALLPAPERS = { ...WALLPAPERS, default: DEFAULT_WALLPAPER };
