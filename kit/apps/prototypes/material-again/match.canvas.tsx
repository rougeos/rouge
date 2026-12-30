// T2753, part 1: the same scene as compare.py draws with the real compositor, drawn here as the
// preview of T1604 drew it (its "In Between": the fill tinted by the wallpaper's color, over a 30 pt
// blur with saturation 2.4). Held entries, one a wallpaper; no text, so that numbers can be read.
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { WallpaperField } from "../materials/wallpaperField.tsx";
import { STRENGTH, sample, tint, type Wallpaper } from "../materials/wallpaper-tint.ts";
import { MATCH_WALLPAPERS } from "./match-wallpapers.ts";

//
// Constants.
//

// As compare.py has them.
const W = 1000, H = 640;
const BLOCKS = [
  { at: [120, 90], size: [520, 380], color: "#ffffff" },
  { at: [160, 300], size: [220, 140], color: "#000000" },
  { at: [420, 130], size: [180, 140], color: "#d0342c" },
] as const;
const FRONT = { x: 380, y: 240, w: 500, h: 340 } as const;

//
// Style.
//

const Stage = tiwi.view`
  relative
  overflow-hidden
`;

const Panel = tiwi.view`
  rounded-window
  corner-continuous
`;

//
// Component.
//

function scene(wallpaper: Wallpaper) {
  const color = sample(wallpaper, [W, H], [0, 0, W, H]);
  const tinted = { l: tint("#f2f2f2", color, STRENGTH.strong), d: tint("#1b1b1b", color, STRENGTH.strong) };
  return (
    <Stage style={{ w: W, h: H }}>
      <WallpaperField wallpaper={wallpaper} w={W} h={H} />
      {BLOCKS.map(({ at, size, color: fill }) => <view key={fill} style={{ abs: [at[0], at[1]], w: size[0], h: size[1], fill }} />)}
      <Panel style={{ abs: [FRONT.x, FRONT.y], w: FRONT.w, h: FRONT.h, fill: { l: `${tinted.l}d6`, d: `${tinted.d}d9` }, bblur: 30, bsat: 2.4 }} />
      {/* The probe's window paints black at 3 of 255 over its material. */}
      <Panel style={{ abs: [FRONT.x, FRONT.y], w: FRONT.w, h: FRONT.h, fill: "#00000003" }} />
    </Stage>
  );
}

const OPTIONS = { group: "Lab/Materials", size: [W, H] as [number, number], padding: 0 };

export const MatchWarm = entry("Material, held: desktop match, warm", () => scene(MATCH_WALLPAPERS.warm), OPTIONS);
export const MatchCold = entry("Material, held: desktop match, cold", () => scene(MATCH_WALLPAPERS.cold), OPTIONS);
export const MatchVivid = entry("Material, held: desktop match, vivid", () => scene(MATCH_WALLPAPERS.vivid), OPTIONS);
export const MatchGray = entry("Material, held: desktop match, gray", () => scene(MATCH_WALLPAPERS.gray), OPTIONS);
export const MatchNight = entry("Material, held: desktop match, night", () => scene(MATCH_WALLPAPERS.night), OPTIONS);
export const MatchBright = entry("Material, held: desktop match, bright", () => scene(MATCH_WALLPAPERS.bright), OPTIONS);
export const MatchDefault = entry("Material, held: desktop match, default", () => scene(MATCH_WALLPAPERS.default), OPTIONS);
