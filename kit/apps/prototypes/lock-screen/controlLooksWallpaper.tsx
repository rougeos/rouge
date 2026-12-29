// What stands behind the lock screen's bar where the looks are compared (T2595): a bright picture and a
// busy one, drawn here, as the shipped screen has the dark gold alone. Each under the veil the lock lays
// over its gold, unless a picture is asked for without.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface ControlLooksWallpaperProps {
  readonly kind: "bright" | "busy";
  readonly w: number;
  readonly h: number;
  readonly isVeiled: boolean;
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

export const ControlLooksWallpaper: FC<ControlLooksWallpaperProps> = props => {
  const { kind, w, h, isVeiled } = props;
  const columns = Math.ceil(w / TILE);

  // `abs`: start, top, end, bottom.
  return (
    <Layout role="none" $kind={kind}>
      {kind === "bright"
        ? [[0.62, -0.1, 420], [0.9, 0.04, 260], [0.2, 0.35, 520], [0.55, 0.62, 380]].map(([x, y, d]) => (
          <Shape key={x} $round role="none" style={{ abs: [x! * w, y! * h], w: d!, h: d!, fill: "#ffffff" }} />
        ))
        : Array.from({ length: columns * Math.ceil(h / TILE) }, (_, i) => (
          <Shape key={i} role="none" style={{ abs: [(i % columns) * TILE, Math.floor(i / columns) * TILE], w: TILE, h: TILE, fill: COLORS[(i * 7 + Math.floor(i / columns) * 3) % COLORS.length]! }} />
        ))}
      {isVeiled ? <Veil role="none" /> : undefined}
    </Layout>
  );
};
