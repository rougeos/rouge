// A pinned folder's picture in the dock (T774, T780): the Downloads role or any other folder, with a
// bar along its bottom while something is downloaded to it.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { FOLDER_PICTURES, type PinnedFolder } from "./dock-apps.ts";
import { DockPicture } from "./dockPicture.tsx";

//
// Props.
//

interface DockFolderFaceProps {
  readonly role: PinnedFolder["role"];
  /** How far a download is, 0 to 1; none under way without it. */
  readonly share: number | undefined;
  readonly tile: number;
}

//
// Style.
//

const Track = tiwi.view`
  absolute
  rounded-full
  overflow-hidden
  bg-black/45
`;

const Done = tiwi.view`
  absolute
  rounded-full
  bg-white
`;

//
// Component.
//

export const DockFolderFace: FC<DockFolderFaceProps> = props => {
  const { role, share, tile } = props;
  const width = tile * 0.76;
  return (
    <>
      <DockPicture of={{ path: FOLDER_PICTURES[role] }} tile={tile} />
      {share != null ? (
        <Track role="none" style={{ abs: [tile * 0.12, tile * 0.8], w: width, h: 5 }}><Done role="none" style={{ abs: [1, 1], w: (width - 2) * share, h: 3 }} /></Track>
      ) : null}
    </>
  );
};
