// Code examples (T148): for the components a developer uses most, the code that makes them in
// TSX and in Rust, side by side and colored, next to the live result, so that the developer
// experience can be read and judged. The note beside it: kit/docs/proposals/developer-experience-notes.md.
//
// Nothing here is retyped: each TSX example is its own file in tsx/, imported twice, once as a
// component (the live result) and once as text (`?raw`, the code shown). The Rust is a file
// too, compiled by the workflow when it can be (crates/kit-macros/examples/) and labeled
// "proposed" when the interface it is written against does not exist (rust-proposed/).
// apps/canvas/test/examples.test.mjs checks both.
import type { FC, ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { EXAMPLES, PAGES, type ExampleInfo } from "./catalog.ts";
import { Example, PROPOSED_NOTE, RUST_LABEL, type ExampleSources } from "./example.tsx";
import { ExamplePage, ExamplePageHeading, ExamplePageProse, ExamplePageTitle } from "./examplePage.tsx";

import { Buttons } from "./tsx/buttons.tsx";
import buttonsTsx from "./tsx/buttons.tsx?raw";
import buttonsRs from "./rust-proposed/buttons.rs.txt?raw";
import { EmailField } from "./tsx/emailField.tsx";
import emailFieldTsx from "./tsx/emailField.tsx?raw";
import emailFieldRs from "./rust-proposed/email_field.rs.txt?raw";
import { SizeSelect } from "./tsx/sizeSelect.tsx";
import sizeSelectTsx from "./tsx/sizeSelect.tsx?raw";
import sizeSelectRs from "./rust-proposed/size_select.rs.txt?raw";
import { NoteCommands } from "./tsx/noteCommands.tsx";
import commandsTsx from "./tsx/noteCommands.tsx?raw";
import commandsRs from "./rust-proposed/commands.rs.txt?raw";
import { PanelCommands } from "./tsx/panelCommands.tsx";
import panelCommandsTsx from "./tsx/panelCommands.tsx?raw";
import panelCommandsRs from "./rust-proposed/panel_commands.rs.txt?raw";
import { EditMenus } from "./tsx/editMenus.tsx";
import editMenusTsx from "./tsx/editMenus.tsx?raw";
import editMenusRs from "./rust-proposed/edit_menus.rs.txt?raw";
import { Notifications } from "./tsx/notifications.tsx";
import notificationsTsx from "./tsx/notifications.tsx?raw";
import notificationsRs from "./rust-proposed/notifications.rs.txt?raw";
import { LayoutPicker } from "./tsx/layoutPicker.tsx";
import layoutPickerTsx from "./tsx/layoutPicker.tsx?raw";
import layoutPickerRs from "./rust-proposed/layout_picker.rs.txt?raw";
import { Documents } from "./tsx/documents.tsx";
import documentsTsx from "./tsx/documents.tsx?raw";
import documentsRs from "./rust-proposed/documents.rs.txt?raw";
import { Inbox } from "./tsx/inbox.tsx";
import inboxTsx from "./tsx/inbox.tsx?raw";
import inboxRs from "./rust-proposed/inbox.rs.txt?raw";
import { MailSidebar } from "./tsx/mailSidebar.tsx";
import mailSidebarTsx from "./tsx/mailSidebar.tsx?raw";
import mailSidebarRs from "./rust-proposed/mail_sidebar.rs.txt?raw";
import { FilesWindow } from "./tsx/filesWindow.tsx";
import filesWindowTsx from "./tsx/filesWindow.tsx?raw";
import filesWindowRs from "./rust-proposed/files_window.rs.txt?raw";
import { DeleteConfirmation } from "./tsx/deleteConfirmation.tsx";
import deleteConfirmationTsx from "./tsx/deleteConfirmation.tsx?raw";
import deleteConfirmationRs from "./rust-proposed/delete_confirmation.rs.txt?raw";
import { Tooltips } from "./tsx/tooltips.tsx";
import tooltipsTsx from "./tsx/tooltips.tsx?raw";
import tooltipsRs from "./rust-proposed/tooltips.rs.txt?raw";
import { Cards } from "./tsx/cards.tsx";
import cardsTsx from "./tsx/cards.tsx?raw";
import cardsRs from "../../../crates/kit-macros/examples/cards.rs?raw";
import { Icons } from "./tsx/icons.tsx";
import iconsTsx from "./tsx/icons.tsx?raw";
import iconsRs from "./rust-proposed/icons.rs.txt?raw";
import { NOTES_FIXTURE, NotesApp } from "./tsx/notesApp.tsx";
import notesAppTsx from "./tsx/notesApp.tsx?raw";
import notesAppRs from "./rust-proposed/notes_app.rs.txt?raw";
import { SettingRowPreview } from "./tsx/settingRow.tsx";
import { CountdownPreview } from "./tsx/countdown.tsx";
import countdownTsx from "./tsx/countdown.tsx?raw";
import countdownRs from "./rust-proposed/countdown.rs.txt?raw";
import settingRowTsx from "./tsx/settingRow.tsx?raw";
import settingRowRs from "./rust-proposed/setting_row.rs.txt?raw";

//
// Constants.
//

/** Each example's live result and texts, by its id in catalog.ts. */
const SOURCES: Record<string, ExampleSources> = {
  "button": { live: () => <Buttons />, tsx: buttonsTsx, rust: buttonsRs },
  "text-field": { live: () => <EmailField />, tsx: emailFieldTsx, rust: emailFieldRs },
  "select": { live: () => <SizeSelect />, tsx: sizeSelectTsx, rust: sizeSelectRs },
  "menus": { live: () => <EditMenus />, tsx: editMenusTsx, rust: editMenusRs },
  "commands": { live: () => <NoteCommands />, tsx: commandsTsx, rust: commandsRs },
  "focus-scopes": { live: () => <PanelCommands />, tsx: panelCommandsTsx, rust: panelCommandsRs },
  "toggles": { live: () => <Notifications />, tsx: notificationsTsx, rust: notificationsRs },
  "segmented": { live: () => <LayoutPicker />, tsx: layoutPickerTsx, rust: layoutPickerRs },
  "table": { live: () => <Documents />, tsx: documentsTsx, rust: documentsRs },
  "template-list": { live: () => <Inbox />, tsx: inboxTsx, rust: inboxRs },
  "sidebar": { live: () => <MailSidebar />, tsx: mailSidebarTsx, rust: mailSidebarRs },
  "window": { live: () => <FilesWindow />, tsx: filesWindowTsx, rust: filesWindowRs },
  "dialog": { live: () => <DeleteConfirmation />, tsx: deleteConfirmationTsx, rust: deleteConfirmationRs },
  "tooltip": { live: () => <Tooltips />, tsx: tooltipsTsx, rust: tooltipsRs },
  "animated-number": { live: () => <CountdownPreview />, tsx: countdownTsx, rust: countdownRs },
  "styling": { live: () => <Cards />, tsx: cardsTsx, rust: cardsRs },
  "icon": { live: () => <Icons />, tsx: iconsTsx, rust: iconsRs },
  "app": { live: () => <NotesApp />, tsx: notesAppTsx, rust: notesAppRs },
  "setting-row": { live: () => <SettingRowPreview />, tsx: settingRowTsx, rust: settingRowRs },
};

const GROUP = "Code examples";
const settings = { group: GROUP, size: "content" as const, padding: 0, center: false };

const rustState = (e: ExampleInfo) => RUST_LABEL[e.rust];

//
// Props.
//

interface PageProps {
  readonly id: string;
}

interface RowProps {
  readonly cells: ReactNode[];
  readonly widths: number[];
  readonly isHead?: boolean;
}

//
// Style.
//

const GapTable = tiwi.view`
  flex
  flex-col
  rounded-xl
  corner-continuous
  border-hairline
  border-line-1
  overflow-hidden
`;

const TableRow = tiwi.view`
  flex
  flex-row
  items-start
  gap-4
  px-4
  py-2
  border-b
  border-line-0

  ${{
    head: "bg-fill-1",
  }}
`;

const Cell = tiwi.text`
  text-xs
  text-primary
  whitespace-normal

  ${{
    head: "font-semibold",
  }}
`;

const List = tiwi.view`
  flex
  flex-col
  gap-2
`;

const Point = tiwi.text`
  text-sm
  text-primary
  whitespace-normal
`;

//
// Component.
//

const Page: FC<PageProps> = props => {
  const { id } = props;
  const page = PAGES.find((p) => p.id === id)!;
  return (
    <ExamplePage testID={`examples-${id}`}>
      <ExamplePageTitle>{page.title}</ExamplePageTitle>
      {page.examples.map((info) => <Example key={info.id} info={info} sources={SOURCES[info.id]} />)}
    </ExamplePage>
  );
};


const Row: FC<RowProps> = props => {
  const { cells, widths, isHead } = props;
  return (
    <TableRow $head={isHead}>
      {cells.map((c, i) => (
        <view key={i} style={widths[i] ? { w: widths[i], shrink: 0 } : { grow: 1, shrink: 1, min_w: 0 }}>
          <Cell $head={isHead}>{c}</Cell>
        </view>
      ))}
    </TableRow>
  );
};


const OverviewPage: FC = () => {
  const widths = [300, 80, 220, 0];
  return (
    <ExamplePage testID="examples-overview">
      <ExamplePageTitle>Code examples</ExamplePageTitle>
      <ExamplePageProse>
        For the components a developer uses most, the code that makes them, in TSX and in Rust, next to the live result, so that the
        developer experience can be read and judged. The code is shown exactly as it must be written today, awkward parts included.
        Each TSX example is the file the live result is rendered from, never retyped.
      </ExamplePageProse>
      <ExamplePageHeading>How the examples are written</ExamplePageHeading>
      <ExamplePageProse>
        Every example is a component file in the structure of kit/docs/component-style.md: its Props, its Style and its Component,
        each under its separator. Every element's look is a named Tiwi component in the Style section (tiwi.view, tiwi.text, or
        tiwi(Row) and tiwi(Column) for arranging), one utility a line; nothing in the JSX carries a class string, and no look is
        passed as a $gap, $align or $tone prop. The Rust column is the same file in Rust: the same three parts, and a tiwi! block
        declaring the same components with the same classes.
      </ExamplePageProse>
      <ExamplePageHeading>What the Rust interface is today</ExamplePageHeading>
      <ExamplePageProse>
        Styles through tiwi! only: styled components with variants (and icon styles), resolved when the crate is compiled into the
        core's style values. There are no elements, components, state, events, windows, menus, queries or a way to run a Rust app:
        the crate where the runtime goes (crates/kit) is a README. So the Rust column is labeled, per example, with one of three
        states. Whatever the state, its Style section is real: every example's tiwi! block is compiled by the workflow, and a test
        checks that each of its components gives the same style as the TSX twin's, case by case (each variant on its own).
      </ExamplePageProse>
      <List>
        <Point>{`${RUST_LABEL.compiled}: a file the workflow builds (cargo test -p kit-macros); only Styling is whole, since a style is all Rust can express.`}</Point>
        <Point>{`${RUST_LABEL.proposed}: ${PROPOSED_NOTE} Its Style section is compiled and checked; the rest is not. Where spec 13 is silent, the most natural reading was written, and each such choice is listed in the notes below, for you to decide.`}</Point>
        <Point>{`${RUST_LABEL.none}: where spec 13 gives no basis at all. None of the examples needed it.`}</Point>
      </List>
      <ExamplePageHeading>Gaps, example by example</ExamplePageHeading>
      <ExamplePageProse>
        Every proposed example first needs the Rust runtime (spec 13, section 5): elements, components that re-run, use_state, events.
        Beyond it, each needs what the last column says.
      </ExamplePageProse>
      <GapTable>
        <Row isHead widths={widths} cells={["Example", "TSX", "Rust", "Rust also needs"]} />
        {EXAMPLES.map((e) => <Row key={e.id} widths={widths} cells={[e.title, "Works", rustState(e), e.needs]} />)}
      </GapTable>
      <ExamplePageHeading>Questions for you: where an interface does not take a Tiwi component</ExamplePageHeading>
      <ExamplePageProse>Writing every look as a Tiwi component found the places where a library component cannot be given one. Each is written today's way in the examples; the other way is what it would read like.</ExamplePageProse>
      <List>
        <Point>{'Select takes its width as a number: `<Select label="Size" options={SIZES} width={160} />`. Should it take a className, so that `const SizeChoice = tiwi(Select)`w-40`` works like every other look? The same holds for every control built on the pressable (Button, Switch, SegmentedControl): none takes a className.'}</Point>
        <Point>{'A table, a sidebar, a search field and a template list take their size from a wrapper: `const Frame = tiwi.view`w-96 h-44`` around `<Table … />`. Should they be extendable instead, `const DocumentsTable = tiwi(Table)`w-96 h-44``? The template list takes a className but only one class is allowed at a call site, so its rounded frame is a wrapper too.'}</Point>
        <Point>{'Answered (the owner, 2026-12-21, D212): the menu takes its trigger as an element, `trigger={<Button>Edit</Button>}`, and the button takes the press and the popup from the menu by itself, through a pressable context that every library control reads. Nothing is spread.'}</Point>
        <Point>{'Small text: with the library\'s Text and its $tone variant gone from the examples, six of them declare the same `tiwi.text`text-xs text-secondary`` under their own name (Status, Caption, Placeholder). Should the library offer named text components for the common roles (a caption, a label), or is a file\'s own declaration the point?'}</Point>
        <Point>{'Row arranges its children centred unless told otherwise (its default alignment), so `tiwi(Row)`gap-2`` would centre them; the examples write `items-center` or `items-start` every time. The conversion (T161) removes the default, which makes the written one necessary.'}</Point>
        <Point>{'Rust: tiwi! can extend only a component declared in the same crate (its extension is a macro_rules! macro), so an app could not write `Layout = Column "…"` against kit\'s Column unless kit exports those macros; and it cannot extend a component that is not a tiwi! one (Select, Table). A variant option must be an identifier: a group option such as `"1.5"` has no Rust spelling.'}</Point>
      </List>
      <ExamplePageHeading>The awkward parts, in short</ExamplePageHeading>
      <ExamplePageProse>The full list, with code and proposed shapes, is kit/docs/proposals/developer-experience-notes.md. The main ones:</ExamplePageProse>
      <List>
        <Point>One idea, several spellings: a list's selection is `selected` and `onSelect` on the sidebar, `selected` and `onSelectionChange` (an array) on the table and the list; a row's identity is `rowKey` (a function) on the table, `keyField` (a name) on the template list, an `id` field that must be a string on the list.</Point>
        <Point>A visible label is the caller's: a text field or a select takes `label` as its accessible name only, so "Email" is written twice; a switch's visible label is its children; a button's label is its children but an icon button's is `label`.</Point>
        <Point>Library props were bare adjectives (`disabled`, `checked`, `destructive`, `framed`, `filled`) until the conversion (T161) renamed them to predicates (`isDisabled`, `isChecked`, `isDestructive`, `isFramed`, `isFilled`): the TypeScript column now writes them as the Rust column does.</Point>
        <Point>Live queries list their tables by hand and take an unchecked row type: `useLiveQuery{'<Note>'}(sql, [folder, folder], ["notes"])`.</Point>
        <Point>Props that exist only for previews (forceState, defaultOpen, defaultSubmenu, showGlyphs, revealChevrons...) sit beside the real ones in every component's props.</Point>
        <Point>Rust: the choices spec 13 does not make (how props, children, memos, icons, queries and running an app are spelled) are written out in the proposed column and listed in the notes.</Point>
      </List>
    </ExamplePage>
  );
};


//
// Entries.
//

export const Overview = entry("Overview", () => <OverviewPage />, settings);
export const Button = entry("Button", () => <Page id="button" />, settings);
export const TextField = entry("Text field", () => <Page id="text-field" />, settings);
export const Select = entry("Select", () => <Page id="select" />, settings);
export const Menus = entry("Menus", () => <Page id="menus" />, settings);
export const Commands = entry("Commands", () => <Page id="commands" />, settings);
export const FocusScopes = entry("Focus scopes", () => <Page id="focus-scopes" />, settings);
export const SwitchAndCheckbox = entry("Switch and checkbox", () => <Page id="toggles" />, settings);
export const SegmentedControl = entry("Segmented control", () => <Page id="segmented" />, settings);
export const Table = entry("Table", () => <Page id="table" />, settings);
export const LongLists = entry("Long lists", () => <Page id="long-list" />, settings);
export const Sidebar = entry("Sidebar", () => <Page id="sidebar" />, settings);
export const WindowAndToolbar = entry("Window and toolbar", () => <Page id="window" />, settings);
export const Dialog = entry("Dialog", () => <Page id="dialog" />, settings);
export const Tooltip = entry("Tooltip", () => <Page id="tooltip" />, settings);
export const AnimatedNumber = entry("Animated number", () => <Page id="animated-number" />, settings);
export const Styling = entry("Styling", () => <Page id="styling" />, settings);
export const HowAComponentIsWritten = entry("How a component is written", () => <Page id="component" />, settings);
export const Icon = entry("Icon", () => <Page id="icon" />, settings);
export const SmallApp = entry("A small app", () => <Page id="app" />, { ...settings, db: NOTES_FIXTURE });
