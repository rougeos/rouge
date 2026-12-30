// What stands behind the lock screen where its looks are tried (T2742, T2743): the screen's own gold, and
// pictures drawn here that are hard for what stands on them: white, black, a mid gray, a colorful one and a
// busy one, and one that is a bright sky over dark ground, so that the texts stand on different brightness.
// The veil is the black at 30% that the lock screen lays over what is behind it.
import type { FC } from "react";
import { isSnapshot } from "@rouge-kit/canvas";
import { GoldBackground, personColor } from "@rouge-kit/lock-look";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

export type LivePicture = "gold" | "white" | "black" | "gray" | "colorful" | "busy" | "split";

export const PICTURES: readonly LivePicture[] = ["gold", "white", "black", "gray", "colorful", "busy"];

interface LockLivePictureProps {
  readonly picture: LivePicture;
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
    picture: {
      gold: "bg-black",
      white: "bg-white",
      black: "bg-black",
      gray: "bg-[#808080]",
      colorful: "bg-[#2667ff]",
      busy: "bg-[#f4efe2]",
      split: "bg-[#eef3f8]",
    },
  }}
`;

const Shape = tiwi.view`
  absolute

  ${{
    round: "rounded-full",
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

const TILES = ["#111111", "#ffffff", "#e5383b", "#ffbe0b", "#2667ff", "#2a9d5c"];
/** The side of a tile of the busy picture, in points. */
const TILE = 22;
/** Across and down as shares of the screen, the diameter, and the color. */
const BLOBS = [[-0.1, -0.2, 560, "#e5383b"], [0.55, -0.25, 620, "#ffbe0b"], [0.28, 0.42, 420, "#22d3ee"], [0.52, 0.5, 380, "#ff4fa3"], [0.02, 0.62, 440, "#2a9d5c"], [0.74, 0.35, 500, "#8b3dff"]] as const;

export const LockLivePicture: FC<LockLivePictureProps> = props => {
  const { picture, w, h, isVeiled } = props;
  const columns = Math.ceil(w / TILE);

  // `abs`: start, top, end, bottom.
  return (
    <Layout role="none" $picture={picture}>
      {picture === "gold" ? (
        <GoldBackground w={w} h={h} color={personColor("")} speed={1} density="medium" isFrozen={isSnapshot()} veil={0.3} />
      ) : picture === "colorful" ? BLOBS.map(([x, y, d, fill]) => (
        <Shape key={fill} $round role="none" style={{ abs: [x * w, y * h], w: d, h: d, fill }} />
      )) : picture === "busy" ? Array.from({ length: columns * Math.ceil(h / TILE) }, (_, i) => (
        <Shape key={i} role="none" style={{ abs: [(i % columns) * TILE, Math.floor(i / columns) * TILE], w: TILE, h: TILE, fill: TILES[(i * 7 + Math.floor(i / columns) * 3) % TILES.length]! }} />
      )) : picture === "split" ? (
        <Shape role="none" style={{ abs: [0, h * 0.42], w, h: h * 0.58, fill: "#17222c" }} />
      ) : undefined}
      {isVeiled && picture !== "gold" ? <Veil role="none" /> : undefined}
    </Layout>
  );
};
