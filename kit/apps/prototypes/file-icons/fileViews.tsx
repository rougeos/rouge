// The file icons as Files shows them (T1128): its list, with rows of 24 and the icon at 16, and its large
// icons at 96, where a selected item has a gray shape behind the icon and the accent behind the name
// (T775). Among folders, with one item selected in each. A press selects another. Made-up names.
import { useState, type FC } from "react";
import { Column, Pressable, Row, type FolderKind } from "@rouge-kit/components";
import { t, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { FileKind, SignLook } from "./file-drawing.ts";
import { FilePicture } from "./filePicture.tsx";
import { FolderTile } from "./folderTile.tsx";

//
// Types.
//

type Item = { readonly id: string; readonly name: Text } & ({ readonly folder: FolderKind | undefined } | { readonly file: FileKind });

//
// Constants.
//

const ITEMS: readonly Item[] = [
  { id: "documents", name: t`Documents`, folder: "documents" },
  { id: "invoices", name: t`Invoices`, folder: undefined },
  { id: "budget", name: t`Budget.ods`, file: "sheet" },
  { id: "build", name: t`build.rs`, file: "code" },
  { id: "coast", name: t`Coast.svg`, file: "image" },
  { id: "disk", name: t`disk.img`, file: "plain" },
  { id: "ferry", name: t`Ferry.mp4`, file: "video" },
  { id: "lease", name: t`Lease.pdf`, file: "pdf" },
  { id: "notes", name: t`Notes.txt`, file: "text" },
  { id: "photos", name: t`Photos.zip`, file: "archive" },
  { id: "rain", name: t`Rain.flac`, file: "audio" },
  { id: "talk", name: t`Talk.odp`, file: "slides" },
];

//
// Props.
//

interface FileViewsProps {
  readonly look: SignLook;
}

//
// Style.
//

const Views = tiwi(Row)`
  items-start
  gap-8
`;

const List = tiwi(Column)`
  w-[220px]
`;

const Line = tiwi(Pressable)`
  flex
  flex-row
  h-6
  px-2
  gap-2
  items-center
  rounded-md
  corner-continuous

  ${{
    selected: `bg-accent`,
  }}
`;

const Grid = tiwi(Row)`
  flex-wrap
  w-[864px]
`;

const Tile = tiwi(Pressable)`
  flex
  flex-col
  w-36
  pt-2
  pb-1
  gap-1.5
  items-center
`;

const IconBack = tiwi.view`
  absolute
  -inset-1
  rounded-lg
  corner-continuous
  bg-fill-2
`;

const NameBox = tiwi(Row)`
  h-6
  px-1.5
  items-center
  rounded-md
  corner-continuous

  ${{
    selected: `bg-accent`,
  }}
`;

const Name = tiwi.text`
  text-sm
  text-primary

  ${{
    selected: `text-accent-ink`,
  }}
`;

//
// Component.
//

export const FileViews: FC<FileViewsProps> = props => {
  const { look } = props;
  const [inList, setInList] = useState("lease");
  const [inGrid, setInGrid] = useState("notes");

  return (
    <Views>
      <List>
        {ITEMS.map(item => (
          <Line key={item.id} label={item.name} $selected={item.id === inList} onPress={() => setInList(item.id)}>
            {"file" in item ? <FilePicture kind={item.file} look={look} tile={16} /> : <FolderTile kind={item.folder} tile={16} isSelected={item.id === inList} />}
            <Name $selected={item.id === inList}>{item.name}</Name>
          </Line>
        ))}
      </List>
      <Grid>
        {ITEMS.map(item => (
          <Tile key={item.id} label={item.name} onPress={() => setInGrid(item.id)}>
            <view role="none">
              {item.id === inGrid ? <IconBack role="none" /> : undefined}
              {"file" in item ? <FilePicture kind={item.file} look={look} tile={96} /> : <FolderTile kind={item.folder} tile={96} />}
            </view>
            <NameBox $selected={item.id === inGrid}><Name $selected={item.id === inGrid}>{item.name}</Name></NameBox>
          </Tile>
        ))}
      </Grid>
    </Views>
  );
};
