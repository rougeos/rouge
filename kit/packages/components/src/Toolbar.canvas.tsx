// Toolbar and search field: a window's toolbar in its active and inactive states, the toolbar's
// control size (a trial, T013), and the search field's states.
import type { FC } from "react";
import { entry, variants } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { chevronLeft, chevronRight, folderPlus, layoutGrid, layoutList, galleryVertical, panelLeft, share } from "@rouge-kit/icons";
import { WindowFrame } from "./windowFrame.tsx";
import { IconButton } from "./iconButton.tsx";
import { ToolbarGroup } from "./toolbarGroup.tsx";
import { SegmentedControl } from "./segmentedControl.tsx";
import { SearchField, type SearchFieldProps } from "./searchField.tsx";
import { Toolbar, ToolbarSpace, ToolbarTitle } from "./toolbar.tsx";
import { Sidebar } from "./sidebar.tsx";
import { SECTIONS } from "./Sidebar.canvas.tsx";
import { Preview } from "./preview.tsx";
import type { ControlSize } from "./scale.ts";


//
// Constants.
//

const VIEWS = [
  { value: "grid", label: "Icons", icon: layoutGrid, isIconOnly: true },
  { value: "list", label: "List", icon: layoutList, isIconOnly: true },
  { value: "gallery", label: "Gallery", icon: galleryVertical, isIconOnly: true },
];

const fieldStates: Record<string, Partial<SearchFieldProps>> = {
  Empty: {},
  "With Text": { defaultValue: "Reports" },
  Focused: { forceState: ["focus"] },
  "Focused, With Text": { forceState: ["focus"], defaultValue: "Reports" },
  Disabled: { isDisabled: true },
};

//
// Props.
//

interface FilesToolbarProps {
  readonly search?: string;
  readonly size?: ControlSize;
}

interface WindowProps {
  readonly title: string;
  readonly isActive?: boolean;
  readonly search?: string;
  readonly size?: ControlSize;
}

//
// Style.
//

const Note = tiwi.text`
  text-xs
  text-tertiary
  whitespace-normal
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

const WindowNote = tiwi(Note)`
  w-[860px]
`;

const FieldsNote = tiwi(Note)`
  w-[760px]
`;

const SearchBox = tiwi.view`
  w-[180px]
  shrink
`;

const Body = tiwi.view`
  flex
  flex-row
  h-full
`;

const SidebarPane = tiwi.view`
  flex
  flex-col
  w-[200px]
  h-full
  bg-surface-2
  border-r
  border-line-0
`;

const Rest = tiwi.view`
  grow
`;

const Page = tiwi.view`
  flex
  flex-col
  gap-4
  p-6
`;

const Fields = tiwi.view`
  flex
  flex-col
  gap-4
`;

const FieldBox = tiwi.view`
  w-[180px]
`;

//
// Component.
//

/** A file browser's toolbar: navigation, the title, then the view, actions and search at the end. */
const FilesToolbar: FC<FilesToolbarProps> = props => {
  const { search, size } = props;
  return (
    <Toolbar label="Documents">
      <ToolbarGroup label="Navigation">
        <IconButton icon={panelLeft} label="Sidebar" size={size} />
        <IconButton icon={chevronLeft} label="Back" size={size} />
        <IconButton icon={chevronRight} label="Forward" size={size} isDisabled />
      </ToolbarGroup>
      <ToolbarTitle title="Documents" subtitle="12 Items" />
      <ToolbarSpace />
      <SegmentedControl label="View" options={VIEWS} defaultValue="list" size={size} />
      <ToolbarGroup label="Actions">
        <IconButton icon={folderPlus} label="New Folder" size={size} />
        <IconButton icon={share} label="Share" size={size} />
      </ToolbarGroup>
      <SearchBox><SearchField variant="light" defaultValue={search} size={size} /></SearchBox>
    </Toolbar>
  );
};


const Window: FC<WindowProps> = props => {
  const { title, isActive = true, search, size } = props;
  return (
    <WindowFrame title={title} isActive={isActive} width={860} height={300} toolbarSize={size} toolbar={<FilesToolbar search={search} />}>
      <Body>
        <SidebarPane>
          <Sidebar label="Places" sections={SECTIONS.slice(0, 1)} defaultSelected="documents" defaultExpanded={["documents"]} />
        </SidebarPane>
        <Rest />
      </Body>
    </WindowFrame>
  );
};


//
// Entries.
//

export const Toolbars = entry("Toolbar", () => (
  <Page>
    <WindowNote>The window's toolbar (Toolbar in the frame's toolbar area): a group of navigation buttons, the title with a subtitle, flexible space, a segmented control, a group of actions and the search field. 10 pt between items and 4 pt inside a group (ours); icon buttons carry the standard button's fill (owner, 2026-12-15). Forward is disabled. Below, the same window inactive, with a search typed: the title and the controls' icons and segments turn tertiary and the field's text secondary while their fills stay, as macOS dims a toolbar (measured on macOS 27: a toolbar symbol drops to about a third of its contrast, a search field's text to about half; the magnifier, already faint, stays). The window drags by the toolbar's empty areas once the core can say so (not yet).</WindowNote>
    <Window title="Documents" />
    <Window title="Documents (inactive)" isActive={false} search="Reports" />
  </Page>
), { group: "Patterns/Toolbar", size: "content", background: "sunken" });

export const ToolbarSizes = entry("Toolbar: control size (compare)", () => (
  <Page>
    <WindowNote>For the owner to compare. Large (the default now, owner 2026-12-16): controls in a toolbar that are given no size are 28 pt, the sidebar rows' height (icon buttons 28 pt square with 16 pt icons, the segmented control and the search field 28 pt with 14 pt text). Regular: 24 pt, as before (the frame's toolbarSize). A control given a size keeps it. The bar follows the size: the controls plus 8 above and below, the 8 the last control keeps from the window's end edge (T126): 44 pt with large controls, 40 with regular, the window lights centred on the controls.</WindowNote>
    <Caption>Large (default)</Caption>
    <Window title="Large" />
    <Caption>Regular</Caption>
    <Window title="Regular" size="regular" />
  </Page>
), { group: "Patterns/Toolbar", size: "content", background: "sunken" });

export const SearchFields = entry("Search field", () => (
  <Preview>
    <Fields>
      {variants(
        { Base: { variant: "base" as const }, "Light (Toolbar)": { variant: "light" as const } },
        fieldStates,
        (v, s) => <FieldBox><SearchField variant={v.variant} defaultValue={s.defaultValue} forceState={s.forceState} isDisabled={s.isDisabled} /></FieldBox>,
        { columnWidth: 200 },
      )}
      <FieldsNote>A text input with the magnifier before the text and a clear button after it while there is text. Escape clears the field and stays in it (as AppKit's search field); Return reports the search. The caret, selection and focus ring are a text input's. The light variant sits with a toolbar's filled buttons.</FieldsNote>
    </Fields>
  </Preview>
), { group: "Components/Search field", size: "content" });
