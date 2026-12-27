// The faint text comparison (T862): the library's third gray as it is, and its places in the second
// gray as kit/docs/proposals/faint-text.md proposes, side by side on whole screens; what cannot be
// used, in one color; an action's words in the primary ink; and the launcher over a white window. The
// hidden entry is the library's own window, that the copies are compared with.
import { entry } from "@rouge-kit/canvas";
import { Tr, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import {
  Column, IconButton, JoinedButtons, Row, SearchField, Sidebar, Table, Toolbar, ToolbarSpace, ToolbarTitle, WindowContent, WindowFrame,
} from "@rouge-kit/components";
import { chevronLeft, chevronRight, download, folder, house, monitor } from "@rouge-kit/icons";
import { FaintDisabled } from "./faintDisabled.tsx";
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

const Disabled = tiwi(Column)`
  gap-3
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
      today={t`The title and the buttons go to the third gray; the sidebar stays black or white`}
      proposed={t`All in the second gray, the sidebar too: 4.8 to 5.0 light, 5.4 to 6.6 dark`}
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
      today={t`Shortcuts and the label: 2.1 light, 2.7 dark`}
      proposed={t`Shortcuts 5.3 light, 6.3 dark; Paste's fades with its item: 1.8, 2.2`}
      render={look => <FaintMenu look={look} />}
    />
    <FaintPair
      title={t`What cannot be used: one standard color`}
      today={t`Two ways: controls fade, by more in light than in dark; rows and links are the third gray`}
      proposed={t`One color, the text's own at 40%, in light and in dark`}
      render={look => <Disabled><FaintDrives look={look} /><FaintDisabled look={look} /></Disabled>}
    />
  </Page>
), { group: GROUP, size: [1312, 752], background: "sunken", padding: 24 });

export const FaintActions = entry("Faint text: actions, the launcher (compare)", () => (
  <Page>
    <FaintPair
      title={t`The Store. An action's words`}
      today={t`The accent: 1.9 light, 7.0 dark`}
      proposed={t`Black or white: 17.6 light, 16.4 dark. The accent stays on icons and fills, never on words`}
      render={look => <FaintStore look={look} />}
    />
    <FaintPair
      title={t`The launcher, over a white window`}
      today={t`"Apps" and the magnifier: 5.3 light, 3.8 dark`}
      proposed={t`A stronger second gray on the see-through material: 4.5 dark; light as today`}
      render={look => <FaintLauncher look={look} />}
    />
  </Page>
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
