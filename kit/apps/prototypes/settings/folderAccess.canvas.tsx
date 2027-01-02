// Which folders an app may use, from its first start to Settings (T2891). Made-up apps and answers:
// nothing is read or saved. The controls above the screen are the canvas's, not the product's.
import type { FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { Column, Row, SegmentedControl, Select, Switch } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { SCREEN_H, SCREEN_W } from "../dock/dock-geometry.ts";
import { FolderDesktop } from "./folderDesktop.tsx";
import { FolderFlowProvider } from "./folderFlowProvider.tsx";
import { FOLDER_CASES, NEW_APP, PLAIN_APP, SECOND_APP, type FolderCaseId, type FolderOffers } from "./folderSamples.ts";
import { QuestionScreen } from "./questionScreen.tsx";
import { Settings } from "./settings.tsx";

//
// Constants.
//

const GROUP = "Prototypes/Settings";

const CASE_IDS = Object.keys(FOLDER_CASES) as FolderCaseId[];

const PAGE = { group: GROUP, size: [868, 768], padding: 24, background: "sunken" } as const;

const OFFERS: { value: FolderOffers; label: string }[] = [
  { value: "any", label: "Any Folder" },
  { value: "asked", label: "Only Removed Ones" },
];

// The dialogs' own screens: a part of one for each case, and two whole ones.
const TILE_W = 600, TILE_H = 600;

//
// Props.
//

interface RoundProps {
  readonly folderCase: FolderCaseId;
  readonly hasOlderYes: boolean;
}

interface PageProps {
  readonly app: string;
  readonly testID: string;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-3
`;

const Controls = tiwi(Row)`
  items-center
  gap-3
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

const Sheet = tiwi(Row)`
  flex-wrap
  items-start
  gap-6
  w-[1224px]
`;

const Case = tiwi(Column)`
  gap-2
`;

//
// Component.
//

const TryIt: FC = () => {
  const k = useKnobs({ app: knob<FolderCaseId>("downloads", CASE_IDS), olderYes: false, offers: knob<FolderOffers>("any", ["any", "asked"]) });
  // An app that asks for no files was never allowed any.
  const hasOlderYes = k.olderYes && k.app !== "none";
  return (
    <Page>
      <Controls role="none">
        <Caption>App asks for</Caption>
        <Select label="App asks for" options={CASE_IDS.map((id) => ({ value: id, label: FOLDER_CASES[id].title }))} value={k.app} testID="folder-case" onChange={(v) => setKnobs({ app: v })} />
        <Caption>Older yes to all folders</Caption>
        <Switch label="Older yes to all folders" isChecked={k.olderYes} testID="folder-older" onChange={(v) => setKnobs({ olderYes: v })} />
        <Caption>Add offers</Caption>
        <SegmentedControl label="Add offers" size="small" options={OFFERS} value={k.offers} testID="folder-offers" onChange={(v) => setKnobs({ offers: v })} />
      </Controls>
      <FolderFlowProvider key={`${k.app}-${hasOlderYes}`} folderCase={k.app} hasOlderYes={hasOlderYes} offers={k.offers}>
        <FolderDesktop />
      </FolderFlowProvider>
    </Page>
  );
};

const AppPageRound: FC<RoundProps & PageProps> = props => {
  const { folderCase, hasOlderYes, app, testID } = props;
  const k = useKnobs({ offers: knob<FolderOffers>("any", ["any", "asked"]) });
  return (
    <Page>
      <Controls role="none">
        <Caption>Add offers</Caption>
        <SegmentedControl label="Add offers" size="small" options={OFFERS} value={k.offers} testID={`${testID}-offers`} onChange={(v) => setKnobs({ offers: v })} />
      </Controls>
      <FolderFlowProvider folderCase={folderCase} hasOlderYes={hasOlderYes} offers={k.offers}>
        <Settings structure="rooms" initialPlace={{ area: "apps", thing: "apps", app }} width={820} height={680} testID={testID} />
      </FolderFlowProvider>
    </Page>
  );
};

//
// Entries.
//

export const Try = entry("Folder access: Try it", () => <TryIt />, { group: GROUP, size: [SCREEN_W + 48, SCREEN_H + 88], padding: 24, background: "sunken" });

const TILES: readonly { readonly title: string; readonly id: FolderCaseId; readonly off?: string }[] = [
  { title: FOLDER_CASES.downloads.title, id: "downloads" },
  { title: FOLDER_CASES.two.title, id: "two" },
  { title: FOLDER_CASES.new.title, id: "new" },
  { title: FOLDER_CASES.newInside.title, id: "newInside" },
  { title: FOLDER_CASES.newLong.title, id: "newLong" },
  { title: "One switch off: nothing is created", id: "newInside", off: "xdg-videos/Photos" },
  { title: FOLDER_CASES.eight.title, id: "eight" },
  { title: FOLDER_CASES.five.title, id: "five", off: "xdg-pictures" },
  { title: FOLDER_CASES.publisher.title, id: "publisher" },
  { title: "A very long publisher", id: "downloads" },
  { title: FOLDER_CASES.all.title, id: "all" },
  { title: FOLDER_CASES.none.title, id: "none" },
];

const LONGEST = "a-publisher-with-an-address-that-goes-on-and-on.example.org/teams/and/their/teams/and/more/of/them/flathub";

export const Dialogs = entry("Folder access: the dialog, every case", () => (
  <Sheet role="none">
    {TILES.map(({ title, id, off }) => (
      <Case key={title} role="none">
        <Caption>{title}</Caption>
        <QuestionScreen w={TILE_W} h={TILE_H} asks={FOLDER_CASES[id].asks} off={off}
          publisher={title === "A very long publisher" ? LONGEST : FOLDER_CASES[id].publisher ?? "example.org"} />
      </Case>
    ))}
  </Sheet>
), { group: GROUP, size: [1272, 3900], padding: 24, background: "sunken" });

export const LongNames = entry("Folder access: new folders and long names", () => (
  <Sheet role="none">
    {(["newInside", "newLong"] as const).map((id) => (
      <QuestionScreen key={id} w={TILE_W} h={TILE_H} asks={FOLDER_CASES[id].asks} publisher="example.org" />
    ))}
  </Sheet>
), { group: GROUP, size: [1272, 648], padding: 24, background: "sunken" });

export const Many = entry("Folder access: eight folders, the list scrolls", () => (
  <QuestionScreen w={TILE_W} h={TILE_H} asks={FOLDER_CASES.eight.asks} publisher="example.org" />
), { group: GROUP, size: [TILE_W + 48, TILE_H + 48], padding: 24, background: "sunken" });

export const Small = entry("Folder access: eight folders at 1024 by 640", () => (
  <QuestionScreen w={1024} h={640} asks={FOLDER_CASES.eight.asks} publisher="invent.kde.org/teams/flathub" isAskingMore />
), { group: GROUP, size: [1024, 640], padding: 0 });

export const Common = entry("Folder access: eight folders at 1280 by 800", () => (
  <QuestionScreen w={1280} h={800} asks={FOLDER_CASES.eight.asks} publisher="example.org" isAskingMore />
), { group: GROUP, size: [1280, 800], padding: 0 });

export const OlderYes = entry("Folder access: an app’s page, an older yes", () => (
  <AppPageRound folderCase="downloads" hasOlderYes app={NEW_APP} testID="folder-older-page" />
), PAGE);

export const TwoFolders = entry("Folder access: an app with two folders", () => (
  <AppPageRound folderCase="downloads" hasOlderYes={false} app={SECOND_APP} testID="folder-two-page" />
), PAGE);

export const NoFolder = entry("Folder access: an app that asks for no folder", () => (
  <AppPageRound folderCase="downloads" hasOlderYes={false} app={PLAIN_APP} testID="folder-plain-page" />
), PAGE);
