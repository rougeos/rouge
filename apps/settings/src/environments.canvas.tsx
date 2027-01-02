// An environment's page in the whole Settings window, over made-up environments (T3155). The
// controls above the window are the canvas's own.
import { useState, type FC, type ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { Column, Preview, Row, SegmentedControl, Select } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { accounts, accountsService, appReopening, keyboard, networkAt, sound } from "@rouge-kit/system";
import { bluetoothAt } from "@rouge-kit/system/bluetooth";
import { EnvironmentDialog } from "./environmentDialog.tsx";
import { EnvironmentQuestion } from "./environmentQuestion.tsx";
import {
  DEVELOPMENT, DOWNLOADING, ENVIRONMENTS, EnvironmentSamples, EXPERIMENTS, IMAGES, PROJECTS, WEBSITE, type SampleDownloads, useSampleTerminals,
} from "./environmentSamples.tsx";
import { whatStops } from "./environmentWords.ts";
import { Settings, type SettingsProps } from "./settings.tsx";

//
// Constants.
//

const WINDOW = { width: 980, height: 680 };
// Room for the window's shadow.
const ROOM = 48;
const PAGE = { group: "Apps/Settings", size: [WINDOW.width + 2 * ROOM, WINDOW.height + 2 * ROOM], padding: ROOM, background: "sunken" } as const;

// No service is reached: what has a place is given one that is not there, and the rest is faked.
const refuse = async () => { throw new Error("The canvas changes nothing."); };
const NONE = "/nowhere";
const SERVICES = {
  saved: { area: "environments", size: undefined } as unknown as SettingsProps["saved"],
  output: sound.output,
  sleep: { interface: "com.rougeos.Sleep", socket: { path: NONE } },
  accounts, accountsService,
  answersService: { save: refuse },
  network: networkAt({ file: NONE, socket: NONE }),
  bluetooth: bluetoothAt({ file: NONE, socket: NONE }),
  keyboardSettings: keyboard.settings,
  reopeningSettings: appReopening.settings,
  environmentsService: { create: refuse, rename: refuse, setColor: refuse, setFolders: refuse },
  linksService: { link: refuse, unlink: refuse },
};

const nothing = () => {};
const ENDING = whatStops(DEVELOPMENT, [{ id: "code", name: "Visual Studio Code", isRunning: true, linked: ["development"], hasRefused: false }]);

const CHANGED = { ...DEVELOPMENT, folders: [...DEVELOPMENT.folders, "/home/ada/files/Downloads"], isRestartNeeded: true };

const STARTS = {
  several: { label: "Three environments", environments: ENVIRONMENTS },
  none: { label: "None yet", environments: [] },
  older: { label: "One from before the update", environments: [{ ...WEBSITE, isOlder: true }] },
} as const;
type Start = keyof typeof STARTS;

//
// Props.
//

interface StillProps {
  readonly environments?: typeof ENVIRONMENTS;
  readonly selected?: string;
  /** A question over the window. A still is not modal: the dialog lies in place. */
  readonly children?: ReactNode;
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

const Screen = tiwi.view`
  relative
`;

// The shade of a dialog ends at the window's own edge.
const Over = tiwi.view`
  absolute
  inset-0
  overflow-hidden
  rounded-window
  corner-continuous
`;

//
// Component.
//

/** Something at work or not, in the sample: what a question says follows it. */
const Terminals: FC = () => {
  const { isRunning, setRunning } = useSampleTerminals();

  return (
    <>
      <Caption>Terminals</Caption>
      <SegmentedControl label="Terminals" value={isRunning ? "open" : "closed"} testID="sample-terminals"
        onChange={value => setRunning(value === "open")} options={[{ value: "open", label: "Open" }, { value: "closed", label: "Closed" }]} />
    </>
  );
};

const TryIt: FC = () => {
  const [start, setStart] = useState<Start>("several");
  const [downloads, setDownloads] = useState<SampleDownloads>("work");

  return (
    <EnvironmentSamples environments={STARTS[start].environments} downloads={downloads}>
      <Page role="none">
        <Controls role="none">
          <Caption>Start with</Caption>
          <Select label="Start with" value={start} testID="sample-start" onChange={value => setStart(value as Start)}
            options={(Object.keys(STARTS) as Start[]).map(value => ({ value, label: STARTS[value].label }))} />
          <Caption>Downloads</Caption>
          <SegmentedControl label="Downloads" value={downloads} testID="sample-downloads" onChange={setDownloads}
            options={[{ value: "work", label: "Work" }, { value: "fail", label: "Fail" }, { value: "offline", label: "Offline" }]} />
          <Terminals />
        </Controls>
        <Settings key={start} {...SERVICES} canvasSize={WINDOW} />
      </Page>
    </EnvironmentSamples>
  );
};

const Still: FC<StillProps> = props => {
  const { environments = ENVIRONMENTS, selected, children } = props;

  return (
    <Preview>
      <EnvironmentSamples environments={environments} isStill>
        <Screen role="none" style={{ w: WINDOW.width, h: WINDOW.height }}>
          <Settings {...SERVICES} canvasSize={WINDOW} defaultSelected={selected} />
          {children && <Over role="none">{children}</Over>}
        </Screen>
      </EnvironmentSamples>
    </Preview>
  );
};

//
// Entries.
//

export const Try = entry("Environment: Try it", () => <TryIt />, {
  ...PAGE, size: [WINDOW.width + 2 * ROOM, WINDOW.height + 2 * ROOM + 40], moving: true,
});

export const List = entry("Environment: the list", () => <Still />, PAGE);

export const Ordinary = entry("Environment: an ordinary one", () => <Still selected="website" />, PAGE);

export const NoFolders = entry("Environment: no folders", () => <Still selected="experiments" />, PAGE);

export const Downloading = entry("Environment: being downloaded", () => (
  <Still environments={[DEVELOPMENT, WEBSITE, { ...EXPERIMENTS, setup: DOWNLOADING }]} selected="experiments" />
), { ...PAGE, moving: true });

export const Restart = entry("Environment: restart needed", () => (
  <Still environments={[CHANGED, WEBSITE, EXPERIMENTS]} selected="development" />
), PAGE);

export const RestartQuestion = entry("Environment: the question of Restart", () => (
  <Still environments={[CHANGED, WEBSITE, EXPERIMENTS]} selected="development">
    <EnvironmentQuestion about="restart" name="Development" hasFolders ending={ENDING}
      testID="environment-question" onConfirm={nothing} onCancel={nothing} />
  </Still>
), PAGE);

export const Stopping = entry("Environment: being stopped for a restart", () => (
  <Still environments={[{ ...CHANGED, work: { kind: "restarting" } }, WEBSITE, EXPERIMENTS]} selected="development" />
), { ...PAGE, moving: true });

export const Rebuild = entry("Environment: the question of Rebuild", () => (
  <Still selected="development">
    <EnvironmentQuestion about="rebuild" name="Development" hasFolders ending={ENDING}
      testID="environment-question" onConfirm={nothing} onCancel={nothing} />
  </Still>
), PAGE);

export const Rebuilding = entry("Environment: being rebuilt, the download", () => (
  <Still environments={[{ ...DEVELOPMENT, work: { kind: "rebuilding", phase: "downloading", received: 96_000_000, total: 388_000_000 } }, WEBSITE, EXPERIMENTS]}
    selected="development" />
), { ...PAGE, moving: true });

export const Building = entry("Environment: being rebuilt, no numbers", () => (
  <Still environments={[{ ...DEVELOPMENT, work: { kind: "rebuilding", phase: "building" } }, WEBSITE, EXPERIMENTS]} selected="development" />
), { ...PAGE, moving: true });

export const Replacing = entry("Environment: being rebuilt, the last moment", () => (
  <Still environments={[{ ...DEVELOPMENT, work: { kind: "rebuilding", phase: "replacing" } }, WEBSITE, EXPERIMENTS]} selected="development" />
), { ...PAGE, moving: true });

export const RebuildFailed = entry("Environment: the rebuild failed", () => (
  <Still environments={[{ ...DEVELOPMENT, work: { kind: "rebuildFailed", reason: "diskFull" } }, WEBSITE, EXPERIMENTS]} selected="development" />
), PAGE);

export const Remove = entry("Environment: the question of Remove", () => (
  <Still selected="development">
    <EnvironmentQuestion about="remove" name="Development" hasFolders ending={ENDING}
      testID="environment-question" onConfirm={nothing} onCancel={nothing} />
  </Still>
), PAGE);

export const New = entry("Environment: a new one", () => (
  <Still>
    <EnvironmentDialog environment={undefined} environments={ENVIRONMENTS} images={IMAGES} projects={PROJECTS} problem={undefined}
      isSaving={false} isAvailable testID="environment-new" onSave={nothing} onCancel={nothing} />
  </Still>
), PAGE);
