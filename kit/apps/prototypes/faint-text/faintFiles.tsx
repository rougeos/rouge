// The Files window for the faint text comparison (T862): the library's frame and content card, with
// copies of the sidebar's rows and headers (sidebar.tsx), the table's rows and empty text
// (table.tsx) and the toolbar's search field (textInput.tsx), in the look given.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Tr, t } from "@rouge-kit/intl";
import { Column, Icon, Row, WindowContent, WindowFrame } from "@rouge-kit/components";
import { download, fileText, folder, house, image, monitor, search } from "@rouge-kit/icons";
import type { FaintLook } from "./faint-look.ts";
import { FaintToolbar } from "./faintToolbar.tsx";

//
// Constants.
//

const PLACES = [
  { key: "home", icon: house, title: t`Home` },
  { key: "documents", icon: folder, title: t`Documents` },
  { key: "downloads", icon: download, title: t`Downloads` },
];

const FILES = [
  { key: "garden", icon: folder, name: t`Garden`, kind: t`Folder`, isSelected: false },
  { key: "receipts", icon: folder, name: t`Receipts`, kind: t`Folder`, isSelected: false },
  { key: "reading", icon: fileText, name: t`Reading list.txt`, kind: t`Plain Text`, isSelected: true },
  { key: "sketch", icon: image, name: t`Sketch.png`, kind: t`PNG Image`, isSelected: false },
  { key: "trip", icon: fileText, name: t`Trip itinerary.pdf`, kind: t`PDF Document`, isSelected: true },
];

//
// Props.
//

interface FaintFilesProps {
  readonly look: FaintLook;
  readonly height: number;
  readonly isEmpty: boolean;
  readonly isActive: boolean;
}

//
// Style.
//

// The text starts past the field's 1 pt border too, which this copy does not draw.
const Field = tiwi(Row)`
  items-center
  gap-[7px]
  w-[180px]
  h-7
  px-2.5
  rounded-lg
  corner-continuous
  bg-fill-2
  shrink
`;

const FieldIcon = tiwi(Row)`
  ${{
    look: {
      today: "text-tertiary",
      proposed: "text-secondary",
    },
  }}
`;

const Placeholder = tiwi.text`
  text-sm

  ${{
    look: {
      today: "text-placeholder",
      proposed: "text-secondary",
    },
  }}
`;

const Body = tiwi(Row)`
  grow
  min-h-0
`;

const SidePane = tiwi(Column)`
  w-[180px]
  shrink-0
`;

const Header = tiwi(Row)`
  items-end
  h-7
  px-4
  pb-1
`;

const HeaderText = tiwi.text`
  text-xs
  font-semibold

  ${{
    look: {
      today: "text-tertiary",
      proposed: "text-secondary",
    },
  }}
`;

const Place = tiwi(Row)`
  h-7
  px-2.5
`;

const Pill = tiwi(Row)`
  items-center
  grow
  px-0.75
  rounded-md
  corner-continuous
  text-primary

  ${{
    selected: `
      bg-fill-3
      inactive:bg-fill-2
    `,
    look: {
      today: "",
      proposed: "inactive:text-secondary",
    },
  }}
`;

const IconCell = tiwi(Row)`
  items-center
  justify-center
  w-[22px]
  shrink-0
`;

const PlaceName = tiwi.text`
  text-xs
  ms-0.75
`;

const Columns = tiwi(Row)`
  items-center
  h-7
  shrink-0
  px-[18px]
  border-b
  border-line-1
`;

const ColumnTitle = tiwi.text`
  text-[12px]
  leading-[15px]
  text-secondary

  ${{
    at: {
      name: "grow",
      kind: "w-[110px]",
    },
    look: {
      today: "inactive:text-tertiary",
      proposed: "",
    },
  }}
`;

const Files = tiwi(Column)`
  px-2.5
  py-2
`;

const File = tiwi(Row)`
  items-center
  h-6
  px-2
  rounded-md
  corner-continuous

  ${{
    selected: `
      bg-fill-3
      inactive:bg-fill-2
    `,
  }}
`;

const FileIcon = tiwi(IconCell)`
  me-1
  text-secondary
`;

const Cell = tiwi.text`
  text-xs
  text-primary
  truncate

  ${{
    at: {
      name: "grow",
      kind: "w-[110px]",
    },
  }}
`;

const Empty = tiwi(Column)`
  grow
  items-center
  justify-center
`;

const EmptyText = tiwi.text`
  text-sm

  ${{
    look: {
      today: "text-tertiary",
      proposed: "text-secondary",
    },
  }}
`;

//
// Component.
//

export const FaintFiles: FC<FaintFilesProps> = props => {
  const { look, height, isEmpty, isActive } = props;
  const title = isEmpty ? t`Receipts` : t`Documents`;
  return (
    <WindowFrame title={title} layout="unified" width={620} height={height} isActive={isActive} toolbar={
      <FaintToolbar title={title} subtitle={isEmpty ? t`0 items` : t`2 of 5 selected`} look={look}>
        <Field>
          <FieldIcon $look={look}><Icon icon={search} size={16} /></FieldIcon>
          <Placeholder $look={look}><Tr>Search</Tr></Placeholder>
        </Field>
      </FaintToolbar>
    }>
      <Body>
        <SidePane>
          <Header><HeaderText $look={look}><Tr>Favorites</Tr></HeaderText></Header>
          {PLACES.map(place => (
            <Place key={place.key}>
              <Pill $selected={place.key === "documents"} $look={look}>
                <IconCell><Icon icon={place.icon} size={16} /></IconCell>
                <PlaceName>{place.title}</PlaceName>
              </Pill>
            </Place>
          ))}
          <Header><HeaderText $look={look}><Tr>Devices</Tr></HeaderText></Header>
          <Place>
            <Pill $look={look}>
              <IconCell><Icon icon={monitor} size={16} /></IconCell>
              <PlaceName><Tr>This Computer</Tr></PlaceName>
            </Pill>
          </Place>
        </SidePane>
        <WindowContent>
          <Columns>
            <ColumnTitle $at="name" $look={look}><Tr>Name</Tr></ColumnTitle>
            <ColumnTitle $at="kind" $look={look}><Tr>Kind</Tr></ColumnTitle>
          </Columns>
          {isEmpty ? (
            <Empty><EmptyText $look={look}><Tr>This folder is empty</Tr></EmptyText></Empty>
          ) : (
            <Files>
              {FILES.map(file => (
                <File key={file.key} $selected={file.isSelected}>
                  <FileIcon><Icon icon={file.icon} size={16} /></FileIcon>
                  <Cell $at="name">{file.name}</Cell>
                  <Cell $at="kind">{file.kind}</Cell>
                </File>
              ))}
            </Files>
          )}
        </WindowContent>
      </Body>
    </WindowFrame>
  );
};
