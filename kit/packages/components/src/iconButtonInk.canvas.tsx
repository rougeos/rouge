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
  w-full
  h-full
`;

const SidebarSlot = tiwi.view`
  w-[200px]
  h-full
  shrink-0
`;

const TableSlot = tiwi(Column)`
  w-[760px]
  h-full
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
        <Note>Pressed, open and on with the primary ink: the fill alone shows them, as it already does for a text button, whose label never changes ink. A filled button goes from fill-2 to fill-4; a bare one, which has no fill at rest, from nothing to fill-3; a toggle on is fill-4. That is enough, also for the bare button: its press draws a shape where there was none. So the proposal adds nothing for these states.</Note>
        <Note>Grays in the window's top strip (every distinct ink and fill, within 6 levels, at scale 2), today's and primary. Files: 9 and 7 in light, 8 and 8 in dark. Tasks: 7 and 7, 6 and 6. Messages: 6 and 6, 5 and 5. The icons join the text's ink, but the gray they leave stays wherever something else is in the secondary ink: the segmented control's unselected labels (Tasks' status filter), and in dark a disabled icon in the primary ink (166) no longer matches the disabled segments (122). Other inks that would look out of step beside primary icons, shown here and not changed: the light text button ("Edit", "Share": secondary), the segmented control's unselected labels, the sidebar's rows at rest (icon and label), the search field's glass and placeholder, the table's sort mark and headers, the toolbar's subtitle. To bring along: the light text button and the segmented control's unselected labels, the two that sit in the toolbar beside icon buttons and carry the same weight; the sidebar, the field's placeholder and the table's header keep their lighter ink, which says what they are.</Note>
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
        <WindowFrame title="Documents" width={960} height={300} layout="unified" toolbar={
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
