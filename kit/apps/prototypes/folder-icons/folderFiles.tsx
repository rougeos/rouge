// The four folders as Files shows them (T1907): a list with the icon at 16 beside its name, and the
// grid of large icons at 96, among documents, each with a folder selected.
import { useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t, type Text } from "@rouge-kit/intl";
import { Column, Pressable, Row } from "@rouge-kit/components";
import type { DocumentKind } from "./document-drawings.ts";
import { DocumentPicture } from "./documentPicture.tsx";
import type { Accent, FolderKind, Look } from "./folder-choices.ts";
import { FolderPicture } from "./folderPicture.tsx";

//
// Types.
//

type Item = { readonly id: string; readonly name: Text } & ({ readonly folder: FolderKind } | { readonly file: DocumentKind });

//
// Constants.
//

const ITEMS: readonly Item[] = [
  { id: "documents", name: t`Documents`, folder: "documents" },
  { id: "downloads", name: t`Downloads`, folder: "downloads" },
  { id: "invoices", name: t`Invoices`, folder: "plain" },
  { id: "projects", name: t`Projects`, folder: "projects" },
  { id: "recipes", name: t`Recipes`, folder: "plain" },
  { id: "coast", name: t`Coast.jpg`, file: "image" },
  { id: "lease", name: t`Lease.pdf`, file: "pdf" },
  { id: "notes", name: t`Notes.txt`, file: "text" },
];

//
// Props.
//

interface FolderFilesProps {
  readonly look: Look;
  readonly accent: Accent;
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
  h-7
  px-2
  gap-2
  items-center
  rounded-md

  ${{
    ground: {
      none: ``,
      yellow: `bg-[#f0b100]`,
      blue: `bg-[#2b7fff]`,
    },
  }}
`;

const Grid = tiwi(Row)`
  flex-wrap
  w-[560px]
  gap-1
`;

const Tile = tiwi(Pressable)`
  flex
  flex-col
  w-[136px]
  py-2
  gap-1
  items-center
  rounded-lg
  corner-continuous

  ${{
    ground: {
      none: ``,
      yellow: `bg-[#f0b100]`,
      blue: `bg-[#2b7fff]`,
    },
  }}
`;

const Name = tiwi.text`
  text-sm

  ${{
    ground: {
      none: `text-primary`,
      yellow: `text-accent-ink`,
      blue: `text-white`,
    },
  }}
`;

//
// Component.
//

export const FolderFiles: FC<FolderFilesProps> = props => {
  const { look, accent } = props;
  const [selected, setSelected] = useState("downloads");

  const groundOf = (item: Item) => (item.id === selected ? accent : "none");
  const picture = (item: Item, size: 16 | 96) =>
    "folder" in item ? <FolderPicture look={look} kind={item.folder} size={size} /> : <DocumentPicture kind={item.file} size={size} ground={groundOf(item)} />;

  return (
    <Views>
      <List>
        {ITEMS.map(item => (
          <Line key={item.id} label={item.name} $ground={groundOf(item)} onPress={() => setSelected(item.id)}>
            {picture(item, 16)}
            <Name $ground={groundOf(item)}>{item.name}</Name>
          </Line>
        ))}
      </List>
      <Grid>
        {ITEMS.map(item => (
          <Tile key={item.id} label={item.name} $ground={groundOf(item)} onPress={() => setSelected(item.id)}>
            {picture(item, 96)}
            <Name $ground={groundOf(item)}>{item.name}</Name>
          </Tile>
        ))}
      </Grid>
    </Views>
  );
};
