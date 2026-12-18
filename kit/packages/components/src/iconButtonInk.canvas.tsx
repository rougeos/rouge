// Icon buttons: the icon's ink, for the owner to compare (T180; owner, 2026-12-18: "I'm thinking
// the icons in iconButtons could be darker (light mode) or lighter (dark mode). I'm tired of too
// many shades of grey."). Today's look, the secondary ink at rest turning primary while pressed,
// open or on, beside the proposal, the primary ink at every state with the fill alone marking
// pressed, open and on. The switch sets IconButtonInkContext for this entry only; nothing else
// changes until the owner chooses.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { chevronLeft, chevronRight, panelLeft, share, plus, listFilter, star, house, clock, fileText, download, trash } from "@rouge-kit/icons";
import { Column, Row } from "./layout.tsx";
import { Button, IconButton, IconButtonInkContext, JoinedButtons, ToolbarGroup, type IconButtonInk as Ink } from "./Button.tsx";
import { SegmentedControl } from "./segmentedControl.tsx";
import { SearchField } from "./SearchField.tsx";
import { Toolbar, ToolbarSpace, ToolbarTitle } from "./Toolbar.tsx";
import { WindowFrame } from "./Window.tsx";
import { Sidebar } from "./Sidebar.tsx";
import { FilesTable } from "./Table.canvas.tsx";
import { Preview } from "./preview.tsx";
import type { ControlSize } from "./scale.ts";

//
// Constants.
//

const INKS: { value: Ink; label: string }[] = [
  { value: "secondary", label: "Today's (secondary)" },
  { value: "primary", label: "Primary" },
];

const SIZES: ControlSize[] = ["small", "regular", "large"];

const PLACES = [
  {
    id: "places",
    title: "Places",
    items: [
      { id: "home", label: "Home", icon: house },
      { id: "recents", label: "Recents", icon: clock },
      { id: "documents", label: "Documents", icon: fileText },
      { id: "downloads", label: "Downloads", icon: download },
      { id: "trash", label: "Trash", icon: trash },
    ],
  },
];

//
// Style.
//

const Layout = tiwi(Column)`
  gap-5
  p-6
`;

const Note = tiwi.text`
  w-[900px]
  text-xs
  text-tertiary
  whitespace-normal
`;

const Caption = tiwi.text`
  w-[80px]
  text-xs
  text-secondary
`;

const Label = tiwi.text`
  text-xs
  text-tertiary
`;

const Line = tiwi(Row)`
  items-center
  gap-3
`;

const Cell = tiwi(Column)`
  items-center
  gap-1
`;

const SearchSlot = tiwi.view`
  w-[180px]
  shrink
`;

const Content = tiwi(Row)`
  grow
  min-h-0
`;

const SidebarSlot = tiwi.view`
  w-[200px]
  shrink-0
`;

const TableSlot = tiwi.view`
  grow
  min-w-0
`;

//
// Component.
//

export const IconButtonInk: FC = () => {
  const [ink, setInk] = useState<Ink>("secondary");

  return (
    <IconButtonInkContext.Provider value={ink}>
      <Layout>
        <Note>For the owner to choose (T180). Today an icon button's icon is the secondary ink (58% black, or white in dark) and turns primary (90%) while pressed, open or on; a text button's label is primary at every state. Primary: the icon in the primary ink at every state, as a text button's label, so that pressed, open and on are shown by the fill alone (filled: fill-2 at rest, fill-4 pressed or open; bare: no fill at rest, fill-3 pressed or open; on: fill-4). The light variant (tertiary) and the accent and danger variants are not changed, nor the dimming in an inactive window's toolbar. Switch between light and dark with the canvas's appearance.</Note>
        <SegmentedControl label="Icon Ink" options={INKS} value={ink} testID="icon-ink" onChange={setInk} />
        <Preview>
          <Column $gap="3">
            {SIZES.map(size => (
              <Line key={size}>
                <Caption>{size}</Caption>
                <Cell><IconButton icon={star} label="Filled" size={size} /><Label>Filled</Label></Cell>
                <Cell><IconButton icon={star} label="Filled, pressed" size={size} forceState={["press"]} /><Label>Pressed</Label></Cell>
                <Cell><IconButton icon={star} label="Filled, open" size={size} forceState={["open"]} /><Label>Open</Label></Cell>
                <Cell><IconButton icon={star} label="Filled, on" size={size} checked /><Label>On</Label></Cell>
                <Cell><IconButton icon={star} label="Filled, disabled" size={size} disabled /><Label>Disabled</Label></Cell>
                <Cell><IconButton icon={star} label="Bare" size={size} bare /><Label>Bare</Label></Cell>
                <Cell><IconButton icon={star} label="Bare, pressed" size={size} bare forceState={["press"]} /><Label>Pressed</Label></Cell>
                <Cell><IconButton icon={star} label="Bare, open" size={size} bare forceState={["open"]} /><Label>Open</Label></Cell>
                <Cell><IconButton icon={star} label="Bare, on" size={size} bare checked /><Label>On</Label></Cell>
                <Cell><IconButton icon={star} label="Bare, disabled" size={size} bare disabled /><Label>Disabled</Label></Cell>
                <Cell>
                  <JoinedButtons label="Navigation" size={size}>
                    <IconButton icon={chevronLeft} label="Back" />
                    <IconButton icon={chevronRight} label="Forward" forceState={["press"]} />
                    <IconButton icon={listFilter} label="Filter" checked />
                    <IconButton icon={plus} label="New" disabled />
                  </JoinedButtons>
                  <Label>Joined: rest, pressed, on, disabled</Label>
                </Cell>
                <Cell><Button variant="light" size={size}>Share</Button><Label>Text button</Label></Cell>
              </Line>
            ))}
          </Column>
        </Preview>
        <WindowFrame title="Documents" width={960} height={300} toolbar={
          <Toolbar label="Documents">
            <ToolbarGroup label="Navigation">
              <IconButton icon={panelLeft} label="Sidebar" />
              <JoinedButtons label="Back and Forward">
                <IconButton icon={chevronLeft} label="Back" />
                <IconButton icon={chevronRight} label="Forward" />
              </JoinedButtons>
            </ToolbarGroup>
            <ToolbarTitle title="Documents" subtitle="28 Items" />
            <ToolbarSpace />
            <ToolbarGroup label="Actions">
              <IconButton icon={plus} label="New Folder" />
              <IconButton icon={share} label="Share" bare />
              <Button variant="light">Edit</Button>
            </ToolbarGroup>
            <SearchSlot><SearchField variant="light" /></SearchSlot>
          </Toolbar>
        }>
          <Content>
            <SidebarSlot><Sidebar label="Places" sections={PLACES} defaultSelected="documents" /></SidebarSlot>
            <TableSlot><FilesTable count={8} /></TableSlot>
          </Content>
        </WindowFrame>
      </Layout>
    </IconButtonInkContext.Provider>
  );
};

export const IconButtonInkEntry = entry("Icon buttons: the icon's ink (compare)", () => <IconButtonInk />,
  { group: "Components/Icon button", size: "content", background: "sunken" });
