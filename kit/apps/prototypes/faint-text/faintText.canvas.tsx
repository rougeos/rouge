// The faint text comparison (T862): the library's third gray as it is, and its places in the second
// gray as kit/docs/proposals/faint-text.md proposes, side by side on whole screens; what cannot be
// used, in one fade; and the accents as text. Two entries are hidden: the library's own window, that
// the copies are compared with, and the launcher over a white window, which joins the second page
// once the owner has answered the first question.
import { entry } from "@rouge-kit/canvas";
import { Tr, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import {
  Column, IconButton, JoinedButtons, Row, SearchField, Sidebar, Table, Toolbar, ToolbarSpace, ToolbarTitle, WindowContent, WindowFrame,
} from "@rouge-kit/components";
import { chevronLeft, chevronRight, download, folder, house, monitor } from "@rouge-kit/icons";
import { FaintAccents } from "./faintAccents.tsx";
import { FaintDrives } from "./faintDrives.tsx";
import { FaintFiles } from "./faintFiles.tsx";
import { FaintLauncher } from "./faintLauncher.tsx";
import { FaintMenu } from "./faintMenu.tsx";
import { FaintPair } from "./faintPair.tsx";
import { FaintPreview } from "./faintPreview.tsx";
import { FaintStore } from "./faintStore.tsx";

//
// Constants.
//

const GROUP = "Foundations/Faint text";

const PLACES = [
  { id: "favorites", title: t`Favorites`, items: [
    { id: "home", icon: house, label: t`Home` },
    { id: "documents", icon: folder, label: t`Documents` },
    { id: "downloads", icon: download, label: t`Downloads` },
  ] },
  { id: "devices", title: t`Devices`, items: [{ id: "computer", icon: monitor, label: t`This Computer` }] },
];

//
// Style.
//

const Page = tiwi(Column)`
  gap-5
`;

const Menus = tiwi(Row)`
  gap-4
`;

const MenuCase = tiwi(Column)`
  gap-2
`;

const Note = tiwi.text`
  text-xs
  text-secondary
`;

const Treatment = tiwi(Column)`
  gap-2
  w-[620px]
`;

const Accents = tiwi(Row)`
  gap-6
`;

const SearchBox = tiwi.view`
  w-[180px]
`;

const Body = tiwi(Row)`
  grow
  min-h-0
`;

const SidePane = tiwi(Column)`
  w-[180px]
  shrink-0
`;

//
// Entries.
//

export const FaintWindows = entry("Faint text: two grays (compare)", () => (
  <Page>
    <FaintPair
      title={t`Files, with two files selected`}
      today={t`The count, the headers, the search icon: 2.0 to 2.1 light, 2.6 to 2.7 dark`}
      proposed={t`The second gray: 4.8 to 5.0 light, 5.4 to 6.6 dark`}
      render={look => <FaintFiles look={look} height={236} isEmpty={false} isActive />}
    />
    <FaintPair
      title={t`Files, an empty folder`}
      today={t`"This folder is empty": 2.1 light, 2.5 dark`}
      proposed={t`5.3 light, 6.9 dark`}
      render={look => <FaintFiles look={look} height={236} isEmpty isActive />}
    />
    <FaintPair
      title={t`Files, in a window behind another`}
      today={t`The title and the buttons are as faint as the count`}
      proposed={t`They dim to the second gray`}
      render={look => <FaintFiles look={look} height={236} isEmpty={false} isActive={false} />}
    />
  </Page>
), { group: GROUP, size: [1312, 960], background: "sunken", padding: 24 });

export const FaintControls = entry("Faint text: Preview, menus, disabled (compare)", () => (
  <Page>
    <FaintPair
      title={t`Preview, the page and the zoom`}
      today={t`2.1 light, 2.7 dark`}
      proposed={t`5.0 light, 6.6 dark`}
      render={look => <FaintPreview look={look} />}
    />
    <FaintPair
      title={t`A menu. Paste cannot be used`}
      today={t`Shortcuts lighter, as you asked in T125: 2.1 light, 2.7 dark`}
      proposed={t`Two ways for the shortcuts: 5.3 light and 6.6 dark, or as today`}
      render={look => look === "today" ? (
        <MenuCase>
          <Note><Tr>Shortcuts and the label in the third gray</Tr></Note>
          <FaintMenu look="today" shortcuts="today" />
        </MenuCase>
      ) : (
        <Menus>
          <MenuCase>
            <Note><Tr>Everything in the second gray</Tr></Note>
            <FaintMenu look="proposed" shortcuts="proposed" />
          </MenuCase>
          <MenuCase>
            <Note><Tr>Only the shortcuts stay lighter</Tr></Note>
            <FaintMenu look="proposed" shortcuts="today" />
          </MenuCase>
        </Menus>
      )}
    />
    <FaintPair
      title={t`Settings. The second Eject cannot be used`}
      today={t`Disabled: 2.4 light; 5.9 dark, there nearly as strong as "Not connected"`}
      proposed={t`Disabled: 2.4 light, as today; 3.0 dark, clearly fainter than the second gray`}
      render={look => <FaintDrives look={look} />}
    />
  </Page>
), { group: GROUP, size: [1312, 700], background: "sunken", padding: 24 });

export const AccentText = entry("Faint text: the accent as text (compare)", () => (
  <Accents>
    <Page>
      <Treatment>
        <Note><Tr>Today: the accent. 1.9 light, 7.0 dark</Tr></Note>
        <FaintStore action="accent" />
      </Treatment>
      <Treatment>
        <Note><Tr>Proposed: its darker shade in light, the accent in dark. 4.9 light, 7.0 dark</Tr></Note>
        <FaintStore action="shade" />
      </Treatment>
      <Treatment>
        <Note><Tr>Or no accent: the primary ink, as in the Store’s newer drawing. 17.6 light, 16.4 dark</Tr></Note>
        <FaintStore action="primary" />
      </Treatment>
    </Page>
    <Treatment>
      <Note><Tr>Every accent of the Settings prototype, on a window’s content</Tr></Note>
      <FaintAccents />
    </Treatment>
  </Accents>
), { group: GROUP, size: [1312, 560], background: "sunken", padding: 24 });

export const LibraryWindow = entry("Faint text: the library's own window", () => (
  <WindowFrame title={t`Receipts`} layout="unified" width={620} height={236} toolbar={
    <Toolbar label={t`Receipts`}>
      <JoinedButtons label={t`Navigation`}>
        <IconButton icon={chevronLeft} label={t`Back`} />
        <IconButton icon={chevronRight} label={t`Forward`} isDisabled />
      </JoinedButtons>
      <ToolbarTitle title={t`Receipts`} subtitle={t`0 items`} />
      <ToolbarSpace />
      <SearchBox><SearchField variant="light" /></SearchBox>
    </Toolbar>
  }>
    <Body>
      <SidePane><Sidebar label={t`Places`} sections={PLACES} defaultSelected="documents" /></SidePane>
      <WindowContent>
        <Table label={t`Receipts`} columns={[{ id: "name", title: t`Name`, value: () => "" }, { id: "kind", title: t`Kind`, width: 120, value: () => "" }]} rows={[]} rowKey={() => ""} emptyText={t`This folder is empty`} />
      </WindowContent>
    </Body>
  </WindowFrame>
), { group: "Lab/Faint text", hidden: true, size: [668, 284], background: "sunken", padding: 24 });

export const LauncherOverWhite = entry("Faint text: the launcher over a white window", () => (
  <FaintPair
    title={t`The launcher, over a white window`}
    today={t`"Apps" and the magnifier: 3.8 dark, 5.3 light`}
    proposed={t`A stronger second gray on the see-through material: 4.5 dark; light as today`}
    render={look => <FaintLauncher look={look} />}
  />
), { group: "Lab/Faint text", hidden: true, size: [1312, 370], background: "sunken", padding: 24 });
