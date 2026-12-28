// The four folders at every size they are shown at, between two app icons (T1907): whether they are as
// large to the eye. The first folder of each line has the height of the round before.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import { APPS } from "../dock/dock-apps.ts";
import { DockPicture } from "../dock/dockPicture.tsx";
import { KINDS } from "./folder-choices.ts";
import type { MarkLook } from "./folder-drawing.ts";
import { FolderPicture } from "./folderPicture.tsx";

//
// Constants.
//

const SIZES = [96, 64, 48, 40, 16] as const;

//
// Props.
//

interface FolderSizesProps {
  readonly mark: MarkLook;
  readonly accent: string;
  /** With the folder as high as it was in the round before, to compare. */
  readonly hasFormer?: boolean;
}

//
// Style.
//

const Table = tiwi(Column)`
  gap-3
`;

const Line = tiwi(Row)`
  items-center
  gap-4
`;

const Size = tiwi.text`
  w-6
  text-xs
  text-secondary
  tabular-nums
`;

//
// Component.
//

export const FolderSizes: FC<FolderSizesProps> = props => {
  const { mark, accent, hasFormer } = props;
  return (
    <Table>
      {SIZES.map(size => (
        <Line key={size}>
          <Size>{size}</Size>
          {hasFormer ? <FolderPicture kind="plain" mark={mark} accent={accent} rows={12} size={size} /> : null}
          {hasFormer ? <view role="none" style={{ w: size, h: size }}><DockPicture path={APPS.music.icon} tile={size} /></view> : null}
          {KINDS.map(kind => <FolderPicture key={kind} kind={kind} mark={mark} accent={accent} size={size} />)}
          {hasFormer ? <view role="none" style={{ w: size, h: size }}><DockPicture path={APPS.files.icon} tile={size} /></view> : null}
        </Line>
      ))}
    </Table>
  );
};
