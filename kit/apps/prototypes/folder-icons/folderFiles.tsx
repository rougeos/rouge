// The four folders as Files shows them (T1907): its list, with rows of 24 and the icon at 16, and its
// large icons at 96, where a selected item has a gray shape behind the icon and the accent behind the
// name (T775). Among documents, with one item selected in each.
import { useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { t, type Text } from "@rouge-kit/intl";
import { Column, Pressable, Row, accentInk } from "@rouge-kit/components";
import type { DocumentKind } from "./document-drawings.ts";
import { DocumentPicture } from "./documentPicture.tsx";
import type { Accent } from "./folder-choices.ts";
import type { FolderKind, MarkLook } from "./folder-drawing.ts";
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
  readonly mark: MarkLook;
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
  h-6
  px-2
  gap-2
  items-center
  rounded-md
`;

const Grid = tiwi(Row)`
  flex-wrap
  w-[576px]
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
`;

const Name = tiwi.text`
  text-sm

  ${{
    ink: {
      rest: `text-primary`,
      dark: `text-[#1a1a1a]`,
      light: `text-white`,
    },
  }}
`;

//
// Component.
//

export const FolderFiles: FC<FolderFilesProps> = props => {
  const { mark, accent } = props;
  const [inList, setInList] = useState("downloads");
  const [inGrid, setInGrid] = useState("projects");

  const ink = accentInk(accent.l) === "#ffffff" ? "light" : "dark";
  const fill = { fill: { l: accent.l, d: accent.d } };

  return (
    <Views>
      <List>
        {ITEMS.map(item => {
          const isSelected = item.id === inList;
          return (
            <Line key={item.id} label={item.name} style={isSelected ? fill : {}} onPress={() => setInList(item.id)}>
              {"folder" in item
                ? <FolderPicture kind={item.folder} mark={mark} accent={accent.l} isSelected={isSelected} size={16} />
                : <DocumentPicture kind={item.file} size={16} ink={isSelected ? ink : "rest"} />}
              <Name $ink={isSelected ? ink : "rest"}>{item.name}</Name>
            </Line>
          );
        })}
      </List>
      <Grid>
        {ITEMS.map(item => {
          const isSelected = item.id === inGrid;
          return (
            <Tile key={item.id} label={item.name} onPress={() => setInGrid(item.id)}>
              <view role="none">
                {isSelected ? <IconBack role="none" /> : null}
                {"folder" in item
                  ? <FolderPicture kind={item.folder} mark={mark} accent={accent.l} size={96} />
                  : <DocumentPicture kind={item.file} size={96} ink="rest" />}
              </view>
              <NameBox style={isSelected ? fill : {}}><Name $ink={isSelected ? ink : "rest"}>{item.name}</Name></NameBox>
            </Tile>
          );
        })}
      </Grid>
    </Views>
  );
};
