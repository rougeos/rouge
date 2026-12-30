// What stands behind the lock screen where the field's looks are compared (T2742): a dark, a bright
// and a busy picture, drawn here, each under the veil of black at 30% that the lock lays over the foot
// of what is behind it. The shipped screen has the gold alone.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface LockFieldWallpaperProps {
  readonly kind: "dark" | "bright" | "busy";
  readonly w: number;
  readonly h: number;
}

//
// Style.
//

const Layout = tiwi.view`
  absolute
  inset-0
  overflow-hidden

  ${{
    kind: {
      dark: `bg-[#0c1220]`,
      bright: `bg-[#e8f1fb]`,
      busy: `bg-[#f4efe2]`,
    },
  }}
`;

const Shape = tiwi.view`
  absolute

  ${{
    round: `rounded-full`,
  }}
`;

const Veil = tiwi.view`
  absolute
  inset-0
  bg-black/30
`;

//
// Component.
//

const COLORS = ["#111111", "#ffffff", "#e5383b", "#ffbe0b", "#2667ff", "#2a9d5c"];
/** The side of a tile of the busy picture, in points. */
const TILE = 22;
/** Circles: across and down as shares of the screen, and the diameter. */
const CIRCLES = [[0.62, -0.1, 420], [0.42, 0.74, 260], [0.2, 0.35, 520], [0.55, 0.62, 380]] as const;

export const LockFieldWallpaper: FC<LockFieldWallpaperProps> = props => {
  const { kind, w, h } = props;
  const columns = Math.ceil(w / TILE);

  // `abs`: start, top, end, bottom.
  return (
    <Layout role="none" $kind={kind}>
      {kind === "busy"
        ? Array.from({ length: columns * Math.ceil(h / TILE) }, (_, i) => (
          <Shape key={i} role="none" style={{ abs: [(i % columns) * TILE, Math.floor(i / columns) * TILE], w: TILE, h: TILE, fill: COLORS[(i * 7 + Math.floor(i / columns) * 3) % COLORS.length]! }} />
        ))
        : CIRCLES.map(([x, y, d]) => (
          <Shape key={x} $round role="none" style={{ abs: [x * w, y * h], w: d, h: d, fill: kind === "bright" ? "#ffffff" : "#1b2a4a" }} />
        ))}
      <Veil role="none" />
    </Layout>
  );
};
