// A folder's picture in the dock while something is downloaded to it (T1907): today's bar, and three
// places and colors for it on the new folder. Its measures are parts of the tile, so that the bar
// stays on the folder's front at every size of the dock.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { DockPicture } from "../dock/dockPicture.tsx";

//
// Constants.
//

/** Where the front of the folder ends, above its side (796 of the drawing's 1024). */
const FOOT = 0.841;

//
// Props.
//

export type BarLook = "today" | "front" | "light" | "foot";

interface FolderProgressProps {
  readonly picture: string;
  readonly bar: BarLook;
  /** How far the download is, 0 to 1. */
  readonly share: number;
  readonly tile: number;
}

//
// Style.
//

const Track = tiwi.view`
  absolute
  rounded-full
  overflow-hidden
  ${{
    tone: { dark: "bg-black/45", light: "bg-white/35" },
  }}
`;

const Done = tiwi.view`
  absolute
  rounded-full
  bg-white
`;

const Front = tiwi.view`
  absolute
  overflow-hidden
  corner-continuous
`;

const FootTrack = tiwi.view`
  absolute
  bg-black/40
`;

const FootDone = tiwi.view`
  absolute
  bg-white
`;

//
// Component.
//

export const FolderProgress: FC<FolderProgressProps> = props => {
  const { picture, bar, share, tile } = props;
  const inset = Math.round(tile * 0.125), width = tile - 2 * inset;
  const foot = tile * FOOT, height = Math.max(3, Math.round(tile * 0.05));
  // On whole points, and as low as the front allows: the arrow's tip ends just above it.
  const top = Math.floor(foot - height);
  return (
    <>
      <DockPicture path={picture} tile={tile} />
      {bar === "today" ? (
        <Track $tone="dark" role="none" style={{ abs: [tile * 0.12, tile * 0.8], w: tile * 0.76, h: 5 }}>
          <Done role="none" style={{ abs: [1, 1], w: (tile * 0.76 - 2) * share, h: 3 }} />
        </Track>
      ) : null}
      {bar === "front" || bar === "light" ? (
        <Track $tone={bar === "light" ? "light" : "dark"} role="none" style={{ abs: [inset, top], w: width, h: height }}>
          <Done role="none" style={{ abs: [0, 0], w: Math.max(height, width * share), h: height }} />
        </Track>
      ) : null}
      {bar === "foot" ? (
        <Front role="none" style={{ abs: [0, foot - tile / 2], w: tile, h: tile / 2, radius: tile * 0.12 }}>
          <FootTrack role="none" style={{ abs: [0, tile / 2 - height - 1], w: tile, h: height + 1 }} />
          <FootDone role="none" style={{ abs: [0, tile / 2 - height - 1], w: tile * share, h: height + 1 }} />
        </Front>
      ) : null}
    </>
  );
};
