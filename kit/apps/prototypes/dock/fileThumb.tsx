// A file's small picture in a pinned folder's panel (T780): an image shows itself (colors stand in
// for a photo), anything else a sheet of paper with the glyph of its kind.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { fileArchive, fileMusic, fileSpreadsheet, fileText, type Icon as IconData } from "@rouge-kit/icons";
import { Icon } from "@rouge-kit/components";
import type { FileKind, FolderItem } from "./dock-apps.ts";

//
// Constants.
//

const GLYPHS: Record<Exclude<FileKind, "image">, IconData> = { document: fileText, sheet: fileSpreadsheet, archive: fileArchive, audio: fileMusic };

//
// Props.
//

interface FileThumbProps {
  readonly item: FolderItem;
  /** The square it is fitted in. */
  readonly size: number;
}

//
// Style.
//

const Box = tiwi.view`
  flex
  items-center
  justify-center
  shrink-0
`;

const Photo = tiwi.view`
  overflow-hidden
  border-hairline
  border-line-2
`;

const Paper = tiwi.view`
  flex
  items-center
  justify-center
  bg-surface-1
  dark:bg-surface-3
  text-secondary
  border-hairline
  border-line-2
`;

//
// Component.
//

export const FileThumb: FC<FileThumbProps> = props => {
  const { item, size } = props;
  const radius = Math.max(2, size / 14);

  return (
    <Box role="none" style={{ w: size, h: size }}>
      {item.kind === "image" ? (
        <Photo role="none" style={{ w: size, h: size * 0.75, radius, grad: { a: 180, s: (item.colors ?? []).map((color, i) => [i / 2, color]) } }} />
      ) : (
        <Paper role="none" style={{ w: size * 0.76, h: size, radius }}><Icon icon={GLYPHS[item.kind]} size={Math.round(size * 0.42)} stroke={1.5} /></Paper>
      )}
    </Box>
  );
};
