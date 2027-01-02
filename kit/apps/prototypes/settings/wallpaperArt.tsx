// One wallpaper at any size (T372): its photo where there is one, or a drawn stand-in (wallpapers.ts):
// hills, a sea under a sky, a skyline, petals up close, or a plain color. The stand-ins are ours, made
// of circles, boxes and gradients; everything is a share of the box, so a small picture and a large one
// are the same picture. Hidden from assistive technology: what holds it says its name.
import type { FC } from "react";
import { Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { wallpaperOf, type Drawing } from "./wallpapers.ts";

//
// Constants.
//

// Each ridge: its circle's diameter in picture widths, its crest's height and place as shares of the
// picture, and how near it is (0 far, 1 near).
const RIDGES = [
  { d: 3.2, top: 0.52, x: 0.2, near: 0 },
  { d: 2.2, top: 0.62, x: 0.85, near: 0.35 },
  { d: 1.8, top: 0.74, x: 0.3, near: 0.68 },
  { d: 2.6, top: 0.86, x: 0.7, near: 1 },
] as const;

// Each tower: its place, its width and its height as shares of the picture.
const FAR_TOWERS = [[0, 0.09, 0.34], [0.1, 0.07, 0.46], [0.18, 0.11, 0.3], [0.31, 0.06, 0.52], [0.38, 0.12, 0.36], [0.52, 0.08, 0.44], [0.61, 0.1, 0.32], [0.73, 0.07, 0.5], [0.81, 0.12, 0.38], [0.94, 0.08, 0.42]] as const;
const NEAR_TOWERS = [[0.02, 0.13, 0.2], [0.17, 0.09, 0.28], [0.28, 0.15, 0.16], [0.46, 0.08, 0.32], [0.56, 0.16, 0.2], [0.75, 0.1, 0.27], [0.87, 0.14, 0.18]] as const;

// Each petal: its centre and its diameter, in picture widths, and how near it is.
const PETALS = [[0.2, 0.15, 0.9, 0.1], [0.85, 0.2, 0.8, 0.3], [0.1, 0.75, 0.75, 0.5], [0.95, 0.75, 0.85, 0.7], [0.5, 0.55, 0.5, 0.85], [0.52, 0.52, 0.24, 1]] as const;

const channels = (hex: string) => [1, 3, 5].map((i) => parseInt(hex.slice(i, i + 2), 16));

/** The color between two, `t` of the way from the first. */
const between = (a: string, b: string, t: number) => {
  const to = channels(b);
  return `#${channels(a).map((v, i) => Math.round(v + (to[i]! - v) * t).toString(16).padStart(2, "0")).join("")}`;
};

/** Where the sun or the moon is across the picture: to one side, clear of the lock screen's clock. */
const sunAt = (shift: number) => (shift < 0.5 ? 0.16 + shift * 0.2 : 0.64 + shift * 0.2);

//
// Props.
//

interface WallpaperArtProps {
  readonly id: string;
  readonly w: number;
  readonly h: number;
}

interface DrawingProps {
  readonly drawing: Drawing;
  readonly w: number;
  readonly h: number;
}

//
// Style.
//

const Frame = tiwi.view`
  absolute
  overflow-hidden
`;

const Shape = tiwi.view`
  absolute
`;

const Round = tiwi.view`
  absolute
  rounded-full
`;

const Photo = tiwi(Image)`
  absolute
`;

//
// Component.
//

const Shapes: FC<DrawingProps> = props => {
  const { drawing, w, h } = props;
  const { kind, far, near, shift, sky } = drawing;
  const along = (x: number) => (x + shift) % 1;

  switch (kind) {
    case "hills":
      return RIDGES.map((r) => {
        const d = r.d * w;
        const color = between(far, near, r.near);
        return <Round key={r.top} role="none" style={{ abs: [along(r.x) * w - d / 2, r.top * h], w: d, h: d, grad: { a: 180, s: [[0, between(color, sky[1], 0.25)], [Math.min(1, (h * 0.4) / d), color], [1, color]] } }} />;
      });
    case "sea":
      return (
        <>
          <Shape role="none" style={{ abs: [0, h * 0.58], w, h: h * 0.42 + 1, grad: { a: 180, s: [[0, far], [1, near]] } }} />
          {[0.6, 0.65, 0.71, 0.78, 0.87].map((y, i) => (
            <Round key={y} role="none" style={{ abs: [sunAt(shift) * w - w * (0.05 + i * 0.035), y * h], w: w * (0.1 + i * 0.07), h: Math.max(0.5, h * 0.008 * (1 + i * 0.4)), fill: drawing.sun ?? sky[1], opacity: 0.5 - i * 0.07 }} />
          ))}
        </>
      );
    case "city":
      return [FAR_TOWERS, NEAR_TOWERS].flatMap((towers, row) => towers.map(([x, width, height], i) => {
        const color = between(far, near, row);
        const left = along(x) * w;
        return <Shape key={`${row}-${i}`} role="none" style={{ abs: [left, h * (1 - height - (row === 0 ? 0.08 : 0))], w: width * w + 0.5, h: h * (height + 0.1), grad: { a: 180, s: [[0, between(color, sky[1], row === 0 ? 0.3 : 0.12)], [1, color]] } }} />;
      }));
    case "petals":
      return PETALS.map(([x, y, d, depth], i) => {
        const size = d * w;
        const color = between(far, near, depth);
        return <Round key={i} role="none" style={{ abs: [(x + (shift - 0.5) * 0.3) * w - size / 2, y * h - size / 2], w: size, h: size, grad: { a: 135 + i * 40, s: [[0, between(color, sky[0], 0.6)], [1, color]] } }} />;
      });
    default:
      return null;
  }
};

export const WallpaperArt: FC<WallpaperArtProps> = props => {
  const { id, w, h } = props;
  const { file, drawing } = wallpaperOf(id);
  const { sky, sun, kind, shift } = drawing;
  const disc = h * (kind === "sea" ? 0.16 : 0.13);

  if (file != null) {
    return <Photo source={{ path: file }} fit="cover" isDecorative style={{ abs: [0, 0], w, h, fill: sky[1] }} />;
  }
  return (
    <Frame role="none" style={{ abs: [0, 0], w, h, grad: { a: kind === "plain" ? 135 : 180, s: [[0, sky[0]], [kind === "plain" ? 1 : 0.65, sky[1]], [1, sky[1]]] } }}>
      {sun != null ? <Round role="none" style={{ abs: [sunAt(shift) * w - disc / 2, h * (kind === "sea" ? 0.38 : 0.26)], w: disc, h: disc, fill: sun }} /> : null}
      <Shapes drawing={drawing} w={w} h={h} />
    </Frame>
  );
};
