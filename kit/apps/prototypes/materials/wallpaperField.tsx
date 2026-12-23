// A wallpaper of T612's exploration (wallpaper-tint.ts) drawn as thin bands across the screen,
// each a gradient through its row of colours: the smooth field the windows take their tint from.
// No image element yet, so a field of colour stands in for a photo. Hidden from assistive
// technology; takes no press.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { bandStops, type Wallpaper } from "./wallpaper-tint.ts";

//
// Constants.
//

// Each band's height in points, at most: thin enough that the step from one to the next does not
// show; a small picture has at least MIN_BANDS of them.
const BAND = 8, MIN_BANDS = 48;

//
// Props.
//

interface WallpaperFieldProps {
  readonly wallpaper: Wallpaper;
  readonly w: number;
  readonly h: number;
}

//
// Style.
//

const Field = tiwi.view`
  overflow-hidden
`;

//
// Component.
//

export const WallpaperField: FC<WallpaperFieldProps> = props => {
  const { wallpaper, w, h } = props;
  const count = Math.max(MIN_BANDS, Math.ceil(h / BAND));
  const band = h / count;
  return (
    <Field role="none" style={{ abs: [0, 0], w, h }}>
      {Array.from({ length: count }, (_, i) => (
        // One point taller than the step, so that no seam shows between two bands.
        <view key={i} role="none" style={{ abs: [0, i * band], w, h: band + 1, grad: { a: 90, s: bandStops(wallpaper, (i + 0.5) / count) } }} />
      ))}
    </Field>
  );
};
