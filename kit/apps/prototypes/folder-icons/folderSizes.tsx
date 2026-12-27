// The four folders at every size they are shown at (T1907).
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import { KINDS, type Look } from "./folder-choices.ts";
import { FolderPicture } from "./folderPicture.tsx";

//
// Constants.
//

const SIZES = [96, 64, 48, 40, 16] as const;

//
// Props.
//

interface FolderSizesProps {
  readonly look: Look;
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
  const { look } = props;
  return (
    <Table>
      {SIZES.map(size => (
        <Line key={size}>
          <Size>{size}</Size>
          {KINDS.map(kind => <FolderPicture key={kind} look={look} kind={kind} size={size} />)}
        </Line>
      ))}
    </Table>
  );
};
