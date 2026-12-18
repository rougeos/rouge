// Toolbar and search field: a window's toolbar in its active and inactive states, the toolbar's
// control size (a trial, T013), and the search field's states.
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

const Note = tiwi.text`text-xs text-tertiary whitespace-normal`;
const Caption = tiwi.text`text-xs text-secondary`;

const VIEWS = [
  { value: "grid", label: "Icons", icon: layoutGrid, isIconOnly: true },
  { value: "list", label: "List", icon: layoutList, isIconOnly: true },
  { value: "gallery", label: "Gallery", icon: galleryVertical, isIconOnly: true },
];

/** A file browser's toolbar: navigation, the title, then the view, actions and search at the end. */
export function FilesToolbar({ search, size }: { search?: string; size?: ControlSize }) {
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
      <view className="w-[180px] shrink"><SearchField variant="light" defaultValue={search} size={size} /></view>
    </Toolbar>
  );
}

function Window({ title, active = true, search, size }: { title: string; active?: boolean; search?: string; size?: ControlSize }) {
  return (
    <WindowFrame title={title} isActive={active} width={860} height={300} toolbarSize={size} toolbar={<FilesToolbar search={search} />}>
      <view className="flex flex-row h-full">
        <view className="flex flex-col w-[200px] h-full bg-surface-2 border-r border-line-0">
          <Sidebar label="Places" sections={SECTIONS.slice(0, 1)} defaultSelected="documents" defaultExpanded={["documents"]} />
        </view>
        <view className="grow" />
      </view>
    </WindowFrame>
  );
}

export const Toolbars = entry("Toolbar", () => (
  <view className="flex flex-col gap-4 p-6">
    <Note className="w-[860px]">The window's toolbar (Toolbar in the frame's toolbar area): a group of navigation buttons, the title with a subtitle, flexible space, a segmented control, a group of actions and the search field. 10 pt between items and 4 pt inside a group (ours); icon buttons carry the standard button's fill (owner, 2026-12-15). Forward is disabled. Below, the same window inactive, with a search typed: the title and the controls' icons and segments turn tertiary and the field's text secondary while their fills stay, as macOS dims a toolbar (measured on macOS 27: a toolbar symbol drops to about a third of its contrast, a search field's text to about half; the magnifier, already faint, stays). The window drags by the toolbar's empty areas once the core can say so (not yet).</Note>
    <Window title="Documents" />
    <Window title="Documents (inactive)" active={false} search="Reports" />
  </view>
), { group: "Patterns/Toolbar", size: "content", background: "sunken" });

export const ToolbarSizes = entry("Toolbar: control size (compare)", () => (
  <view className="flex flex-col gap-4 p-6">
    <Note className="w-[860px]">For the owner to compare. Large (the default now, owner 2026-12-16): controls in a toolbar that are given no size are 28 pt, the sidebar rows' height (icon buttons 28 pt square with 16 pt icons, the segmented control and the search field 28 pt with 14 pt text). Regular: 24 pt, as before (the frame's toolbarSize). A control given a size keeps it. The bar follows the size: the controls plus 8 above and below, the 8 the last control keeps from the window's end edge (T126): 44 pt with large controls, 40 with regular, the window lights centred on the controls.</Note>
    <Caption>Large (default)</Caption>
    <Window title="Large" />
    <Caption>Regular</Caption>
    <Window title="Regular" size="regular" />
  </view>
), { group: "Patterns/Toolbar", size: "content", background: "sunken" });

const fieldStates: Record<string, Partial<SearchFieldProps>> = {
  Empty: {},
  "With Text": { defaultValue: "Reports" },
  Focused: { forceState: ["focus"] },
  "Focused, With Text": { forceState: ["focus"], defaultValue: "Reports" },
  Disabled: { isDisabled: true },
};

export const SearchFields = entry("Search field", () => (
  <Preview>
    <view className="flex flex-col gap-4">
      {variants(
        { Base: { variant: "base" as const }, "Light (Toolbar)": { variant: "light" as const } },
        fieldStates,
        (v, s) => <view className="w-[180px]"><SearchField {...v} {...s} /></view>,
        { columnWidth: 200 },
      )}
      <Note className="w-[760px]">A text input with the magnifier before the text and a clear button after it while there is text. Escape clears the field and stays in it (as AppKit's search field); Return reports the search. The caret, selection and focus ring are a text input's. The light variant sits with a toolbar's filled buttons.</Note>
    </view>
  </Preview>
), { group: "Components/Search field", size: "content" });
