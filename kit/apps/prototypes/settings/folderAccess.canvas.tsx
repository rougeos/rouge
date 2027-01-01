// Which folders an app may use, from its first start to Settings (T2891). Made-up apps and answers:
// nothing is read or saved. The controls above the screen are the canvas's, not the product's.
import type { FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { Column, Row, SegmentedControl, Select, Switch } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { SCREEN_H, SCREEN_W } from "../dock/dock-geometry.ts";
import { FolderDesktop } from "./folderDesktop.tsx";
import { FolderFlowProvider } from "./folderFlowProvider.tsx";
import { FolderQuestion } from "./folderQuestion.tsx";
import { FOLDER_CASES, NEW_APP, SECOND_APP, type FolderCaseId } from "./folderSamples.ts";
import { Settings } from "./settings.tsx";

//
// Constants.
//

const GROUP = "Prototypes/Settings";

const CASE_IDS = Object.keys(FOLDER_CASES) as FolderCaseId[];

const PAGE = { group: GROUP, size: [868, 728], padding: 24, background: "sunken" } as const;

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
  w-[1240px]
`;

const Case = tiwi(Column)`
  gap-2
`;

//
// Component.
//

const TryIt: FC = () => {
  const k = useKnobs({ app: knob<FolderCaseId>("downloads", CASE_IDS), olderYes: false });
  // An app that asks for no files was never allowed any.
  const hasOlderYes = k.olderYes && k.app !== "none";
  return (
    <Page>
      <Controls role="none">
        <Caption>App asks for</Caption>
        <Select label="App asks for" options={CASE_IDS.map((id) => ({ value: id, label: FOLDER_CASES[id].title }))} value={k.app} testID="folder-case" onChange={(v) => setKnobs({ app: v })} />
        <Caption>Older yes to all folders</Caption>
        <Switch label="Older yes to all folders" isChecked={k.olderYes} testID="folder-older" onChange={(v) => setKnobs({ olderYes: v })} />
      </Controls>
      <FolderFlowProvider key={`${k.app}-${hasOlderYes}`} folderCase={k.app} hasOlderYes={hasOlderYes}>
        <FolderDesktop />
      </FolderFlowProvider>
    </Page>
  );
};

const AppPageRound: FC<RoundProps & PageProps> = props => {
  const { folderCase, hasOlderYes, app, testID } = props;
  return (
    <FolderFlowProvider folderCase={folderCase} hasOlderYes={hasOlderYes}>
      <Settings structure="rooms" initialPlace={{ area: "apps", thing: "apps", app }} width={820} height={680} testID={testID} />
    </FolderFlowProvider>
  );
};

//
// Entries.
//

export const Try = entry("Folder access: Try it", () => <TryIt />, { group: GROUP, size: [SCREEN_W + 48, SCREEN_H + 88], padding: 24, background: "sunken" });

export const Dialogs = entry("Folder access: the dialog, every case", () => (
  <Sheet role="none">
    {CASE_IDS.map((id) => (
      <Case key={id} role="none">
        <Caption>{FOLDER_CASES[id].title}</Caption>
        <FolderQuestion asks={FOLDER_CASES[id].asks} onAnswer={() => {}} onRefuse={() => {}} />
      </Case>
    ))}
  </Sheet>
), { group: GROUP, size: [1288, 780], padding: 24, background: "sunken" });

export const OlderYes = entry("Folder access: an app’s page, an older yes", () => (
  <AppPageRound folderCase="downloads" hasOlderYes app={NEW_APP} testID="folder-older-page" />
), PAGE);

export const TwoFolders = entry("Folder access: an app with two folders", () => (
  <AppPageRound folderCase="downloads" hasOlderYes={false} app={SECOND_APP} testID="folder-two-page" />
), PAGE);
