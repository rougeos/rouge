// The toolbar, in the window frame's toolbar area (WindowFrame's `toolbar`): a row of groups of
// controls, a title with an optional subtitle, and flexible space between them.
//
//   <WindowFrame title="Documents" toolbar={
//     <Toolbar label="Documents">
//       <ToolbarGroup label="Navigation">…icon buttons…</ToolbarGroup>
//       <ToolbarTitle title="Documents" subtitle="12 Items" />
//       <ToolbarSpace />
//       <SegmentedControl … />
//       <SearchField … />
//     </Toolbar>
//   } />
//
// Controls in a toolbar that are given no size are large, 28 pt, the sidebar rows' height (the
// owner, 2026-12-16; scale.ts, TOOLBAR_SIZE), or the size the window frame gives its toolbar
// (WindowFrame's `toolbarSize`; "Toolbar: control size (compare)" shows regular). The frame's bar
// is as tall as the controls plus 8 above and below, the 8 the last control keeps from the
// window's end edge (owner, 2026-12-18, T126; Window.tsx, TOOLBAR_INSET).
// Icon buttons in a toolbar carry the standard button's fill, as classic macOS toolbars gave their
// buttons a shape (owner, 2026-12-15); `bare` keeps the fill-less look for comparison. Ours, to
// judge in the canvas: 10 pt between items, 4 pt inside a group (ToolbarGroup); the title 13 pt
// semibold in primary ink with the subtitle 13 pt in tertiary under it; in an inactive window the
// title turns tertiary and the subtitle stays tertiary, and the controls' ink dims to tertiary
// (icon buttons and segments to tertiary, a field's text to secondary; fills stay), as macOS dims them (toolbar-context.ts).
//
// Dragging the window by the toolbar's empty areas is the core's to provide (a region that moves
// the window when pressed and dragged, by meaning); until it exists the toolbar marks nothing.
import type { ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { InToolbar } from "./toolbar-context.ts";

const Bar = tiwi.view`flex flex-row items-center gap-2.5 grow min-w-0 h-full`;
const TitleBlock = tiwi.view`flex flex-col justify-center min-w-0 shrink`;
const Title = tiwi.text`text-xs font-semibold text-primary truncate inactive:text-tertiary`;
const Subtitle = tiwi.text`text-xs text-tertiary truncate`;

export interface ToolbarProps {
  /** The toolbar's accessible name. */
  label?: string;
  children?: ReactNode;
  testID?: string;
}

/** The toolbar's row: groups, a title, spaces and fields, 10 pt apart. */
export function Toolbar({ label, children, testID }: ToolbarProps) {
  return <InToolbar.Provider value={true}><Bar role="toolbar" aria-label={label} testID={testID}>{children}</Bar></InToolbar.Provider>;
}

/** The window's title in the toolbar, with an optional subtitle under it; it is cut before any control is. */
export function ToolbarTitle({ title, subtitle, testID }: { title: string; subtitle?: string; testID?: string }) {
  return (
    // A group, so the title and subtitle stay together (and apart from the controls) for assistive technology.
    <TitleBlock role="group" testID={testID}>
      <Title role="heading">{title}</Title>
      {subtitle ? <Subtitle>{subtitle}</Subtitle> : null}
    </TitleBlock>
  );
}

/** Flexible space: pushes what follows to the toolbar's end. */
export function ToolbarSpace() {
  return <view role="none" className="grow min-w-0" />;
}
