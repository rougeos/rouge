// Code examples (T148): for the components a developer uses most, the code that makes them in
// TSX and in Rust, side by side and colored, next to the live result, so that the developer
// experience can be read and judged. The note beside it: kit/docs/proposals/developer-experience-notes.md.
//
// Nothing here is retyped: each TSX example is its own file in tsx/, imported twice, once as a
// component (the live result) and once as text (`?raw`, the code shown). The Rust is a file
// too, compiled by the workflow when it can be (crates/kit-macros/examples/) and labeled
// "proposed" when the interface it is written against does not exist (rust-proposed/).
// apps/canvas/test/examples.test.mjs checks both.
import type { ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { EXAMPLES, PAGES, type ExampleInfo } from "./catalog.ts";
import { Example, Heading, PAGE_WIDTH, PageFrame, PageTitle, Prose, PROPOSED_NOTE, RUST_LABEL, type ExampleSources } from "./page.tsx";

import { Buttons } from "./tsx/button.tsx";
import buttonTsx from "./tsx/button.tsx?raw";
import buttonRs from "./rust-proposed/button.rs.txt?raw";
import { EmailField } from "./tsx/text-field.tsx";
import textFieldTsx from "./tsx/text-field.tsx?raw";
import textFieldRs from "./rust-proposed/text-field.rs.txt?raw";
import { SizeSelect } from "./tsx/select.tsx";
import selectTsx from "./tsx/select.tsx?raw";
import selectRs from "./rust-proposed/select.rs.txt?raw";
import { EditMenus } from "./tsx/menus.tsx";
import menusTsx from "./tsx/menus.tsx?raw";
import menusRs from "./rust-proposed/menus.rs.txt?raw";
import { Notifications } from "./tsx/toggles.tsx";
import togglesTsx from "./tsx/toggles.tsx?raw";
import togglesRs from "./rust-proposed/toggles.rs.txt?raw";
import { LayoutPicker } from "./tsx/segmented.tsx";
import segmentedTsx from "./tsx/segmented.tsx?raw";
import segmentedRs from "./rust-proposed/segmented.rs.txt?raw";
import { Documents } from "./tsx/table.tsx";
import tableTsx from "./tsx/table.tsx?raw";
import tableRs from "./rust-proposed/table.rs.txt?raw";
import { Inbox } from "./tsx/template-list.tsx";
import templateListTsx from "./tsx/template-list.tsx?raw";
import templateListRs from "./rust-proposed/template-list.rs.txt?raw";
import { MailSidebar } from "./tsx/sidebar.tsx";
import sidebarTsx from "./tsx/sidebar.tsx?raw";
import sidebarRs from "./rust-proposed/sidebar.rs.txt?raw";
import { FilesWindow } from "./tsx/window.tsx";
import windowTsx from "./tsx/window.tsx?raw";
import windowRs from "./rust-proposed/window.rs.txt?raw";
import { DeleteConfirmation } from "./tsx/dialog.tsx";
import dialogTsx from "./tsx/dialog.tsx?raw";
import dialogRs from "./rust-proposed/dialog.rs.txt?raw";
import { Tooltips } from "./tsx/tooltip.tsx";
import tooltipTsx from "./tsx/tooltip.tsx?raw";
import tooltipRs from "./rust-proposed/tooltip.rs.txt?raw";
import { Cards } from "./tsx/styling.tsx";
import stylingTsx from "./tsx/styling.tsx?raw";
import stylingRs from "../../../crates/kit-macros/examples/styling.rs?raw";
import { Icons } from "./tsx/icon.tsx";
import iconTsx from "./tsx/icon.tsx?raw";
import iconRs from "./rust-proposed/icon.rs.txt?raw";
import { NOTES_FIXTURE, NotesApp } from "./tsx/app.tsx";
import appTsx from "./tsx/app.tsx?raw";
import appRs from "./rust-proposed/app.rs.txt?raw";

/** Each example's live result and texts, by its id in catalog.ts. */
const SOURCES: Record<string, ExampleSources> = {
  "button": { live: () => <Buttons />, tsx: buttonTsx, rust: buttonRs },
  "text-field": { live: () => <EmailField />, tsx: textFieldTsx, rust: textFieldRs },
  "select": { live: () => <SizeSelect />, tsx: selectTsx, rust: selectRs },
  "menus": { live: () => <EditMenus />, tsx: menusTsx, rust: menusRs },
  "toggles": { live: () => <Notifications />, tsx: togglesTsx, rust: togglesRs },
  "segmented": { live: () => <LayoutPicker />, tsx: segmentedTsx, rust: segmentedRs },
  "table": { live: () => <Documents />, tsx: tableTsx, rust: tableRs },
  "template-list": { live: () => <Inbox />, tsx: templateListTsx, rust: templateListRs },
  "sidebar": { live: () => <MailSidebar />, tsx: sidebarTsx, rust: sidebarRs },
  "window": { live: () => <FilesWindow />, tsx: windowTsx, rust: windowRs },
  "dialog": { live: () => <DeleteConfirmation />, tsx: dialogTsx, rust: dialogRs },
  "tooltip": { live: () => <Tooltips />, tsx: tooltipTsx, rust: tooltipRs },
  "styling": { live: () => <Cards />, tsx: stylingTsx, rust: stylingRs },
  "icon": { live: () => <Icons />, tsx: iconTsx, rust: iconRs },
  "app": { live: () => <NotesApp />, tsx: appTsx, rust: appRs },
};

const GROUP = "Code examples";
const settings = { group: GROUP, size: "content" as const, padding: 0, center: false };

function Page({ id }: { id: string }) {
  const page = PAGES.find((p) => p.id === id)!;
  return (
    <PageFrame style={{ w: PAGE_WIDTH }} testID={`examples-${id}`}>
      <PageTitle>{page.title}</PageTitle>
      {page.examples.map((info) => <Example key={info.id} info={info} sources={SOURCES[info.id]} />)}
    </PageFrame>
  );
}

// ------------------------------------------------------------------ the overview

const GapTable = tiwi.view`flex flex-col rounded-xl corner-continuous border-hairline border-line-1 overflow-hidden`;
const TableRow = tiwi.view`flex flex-row items-start gap-4 px-4 py-2 border-b border-line-0 ${{ head: "bg-fill-1" }}`;
const Cell = tiwi.text`text-xs text-primary whitespace-normal ${{ head: "font-semibold" }}`;
const List = tiwi.view`flex flex-col gap-2`;
const Point = tiwi.text`text-sm text-primary whitespace-normal`;

function Row({ cells, head, widths }: { cells: ReactNode[]; head?: boolean; widths: number[] }) {
  return (
    <TableRow $head={head}>
      {cells.map((c, i) => (
        <view key={i} style={widths[i] ? { w: widths[i], shrink: 0 } : { grow: 1, shrink: 1, min_w: 0 }}>
          <Cell $head={head}>{c}</Cell>
        </view>
      ))}
    </TableRow>
  );
}

const rustState = (e: ExampleInfo) => RUST_LABEL[e.rust];

function OverviewPage() {
  const widths = [300, 80, 220, 0];
  return (
    <PageFrame style={{ w: PAGE_WIDTH }} testID="examples-overview">
      <PageTitle>Code examples</PageTitle>
      <Prose>
        For the components a developer uses most, the code that makes them, in TSX and in Rust, next to the live result, so that the
        developer experience can be read and judged. The code is shown exactly as it must be written today, awkward parts included.
        Each TSX example is the file the live result is rendered from, never retyped.
      </Prose>
      <Heading>What the Rust interface is today</Heading>
      <Prose>
        Styles through tiwi! only: styled components with variants (and icon styles), resolved when the crate is compiled into the
        core's style values. There are no elements, components, state, events, windows, menus, queries or a way to run a Rust app:
        the crate where the runtime goes (crates/kit) is a README. So the Rust column is labeled, per example, with one of three states.
      </Prose>
      <List>
        <Point>{`${RUST_LABEL.compiled}: a file the workflow builds (cargo test -p kit-macros); today only Styling, whose styles a test checks against the TypeScript.`}</Point>
        <Point>{`${RUST_LABEL.proposed}: ${PROPOSED_NOTE} Nothing compiles it. Where spec 13 is silent, the most natural reading was written, and each such choice is listed in the notes below, for you to decide.`}</Point>
        <Point>{`${RUST_LABEL.none}: where spec 13 gives no basis at all. None of the examples needed it.`}</Point>
      </List>
      <Heading>Gaps, example by example</Heading>
      <Prose>
        Every proposed example first needs the Rust runtime (spec 13, section 5): elements, components that re-run, use_state, events.
        Beyond it, each needs what the last column says.
      </Prose>
      <GapTable>
        <Row head widths={widths} cells={["Example", "TSX", "Rust", "Rust also needs"]} />
        {EXAMPLES.map((e) => <Row key={e.id} widths={widths} cells={[e.title, "Works", rustState(e), e.needs]} />)}
      </GapTable>
      <Heading>The awkward parts, in short</Heading>
      <Prose>The full list, with code and proposed shapes, is kit/docs/proposals/developer-experience-notes.md. The main ones:</Prose>
      <List>
        <Point>One idea, several spellings: a list's selection is `selected` and `onSelect` on the sidebar, `selected` and `onSelectionChange` (an array) on the table and the list; a row's identity is `rowKey` (a function) on the table, `keyField` (a name) on the template list, an `id` field that must be a string on the list.</Point>
        <Point>A visible label is the caller's: a text field or a select takes `label` as its accessible name only, so "Email" is written twice; a switch's visible label is its children; a button's label is its children but an icon button's is `label`.</Point>
        <Point>Sizing needs a wrapper: a search field, a table and a sidebar take their size from a `view` around them; a select alone has `width`.</Point>
        <Point>The menu button is a render prop: `trigger={'{(props) => <Button {...props}>Edit</Button>}'}`.</Point>
        <Point>Layout components use `$`-variants with string digits (`$gap="1.5"`) beside ordinary props (`size="small"`); in Rust a digit cannot name a variant, so the same name cannot carry over.</Point>
        <Point>Live queries list their tables by hand and take an unchecked row type: `useLiveQuery{'<Note>'}(sql, [folder, folder], ["notes"])`.</Point>
        <Point>Props that exist only for previews (forceState, defaultOpen, defaultSubmenu, showGlyphs, revealChevrons...) sit beside the real ones in every component's props.</Point>
        <Point>Rust: the choices spec 13 does not make (how props, children, memos, icons, queries and running an app are spelled) are written out in the proposed column and listed in the notes.</Point>
      </List>
    </PageFrame>
  );
}

// ------------------------------------------------------------------ the entries

export const Overview = entry("Overview", () => <OverviewPage />, settings);
export const Button = entry("Button", () => <Page id="button" />, settings);
export const TextField = entry("Text field", () => <Page id="text-field" />, settings);
export const Select = entry("Select", () => <Page id="select" />, settings);
export const Menus = entry("Menus", () => <Page id="menus" />, settings);
export const SwitchAndCheckbox = entry("Switch and checkbox", () => <Page id="toggles" />, settings);
export const SegmentedControl = entry("Segmented control", () => <Page id="segmented" />, settings);
export const Table = entry("Table", () => <Page id="table" />, settings);
export const LongLists = entry("Long lists", () => <Page id="long-list" />, settings);
export const Sidebar = entry("Sidebar", () => <Page id="sidebar" />, settings);
export const WindowAndToolbar = entry("Window and toolbar", () => <Page id="window" />, settings);
export const Dialog = entry("Dialog", () => <Page id="dialog" />, settings);
export const Tooltip = entry("Tooltip", () => <Page id="tooltip" />, settings);
export const Styling = entry("Styling", () => <Page id="styling" />, settings);
export const Icon = entry("Icon", () => <Page id="icon" />, settings);
export const SmallApp = entry("A small app", () => <Page id="app" />, { ...settings, db: NOTES_FIXTURE });
