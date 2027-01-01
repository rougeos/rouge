// The Storage page inside the whole Settings window of T372.
// All measurements and names are invented. Nothing reads a disk or launches Files.
import { resolve } from "node:path";
import { useState, type FC, type ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { Column, Row, SegmentedControl } from "@rouge-kit/components";
import { fake, Fakes, Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Settings } from "../../../kit/apps/prototypes/settings/settings.tsx";
import { useStorage, type StorageReport } from "./useStorage.ts";

//
// Constants.
//

const GB = 1_000_000_000;
// A single, disjoint disk reading. Programs and runtimes occupy 22 GB
// outside this account, separate from the 24 GB operating system.
// The individual program estimates below never determine these amounts.
const REPORT: StorageReport = {
  diskCapacity: 512 * GB,
  account: {
    capacity: 314 * GB, used: 234 * GB, free: 80 * GB, shared: 84 * GB, appData: 64 * GB,
  },
  sharedPool: 84 * GB,
  programBytes: 10 * GB,
  apps: [
    { id: "photos", name: "Photo Editor", isInstalled: true, bytes: 20 * GB, program: 4 * GB, data: 17 * GB, cache: 2 * GB, temporary: GB },
    { id: "music", name: "Music Player", isInstalled: true, bytes: 16 * GB, program: 2 * GB, data: 14 * GB, cache: 2 * GB, temporary: 0 },
    { id: "maps", name: "Trail Maps", isInstalled: false, bytes: 14 * GB, retained: 14 * GB },
    { id: "calls", name: "Video Calls", isInstalled: true, bytes: 6 * GB, program: 2 * GB, data: 5 * GB, cache: GB, temporary: 0 },
    { id: "browser", name: "Browser", isInstalled: true, bytes: 5 * GB, program: GB, data: 4 * GB, cache: GB, temporary: 0 },
    { id: "mail", name: "Mail", isInstalled: true, bytes: 3 * GB, program: GB, data: 3 * GB, cache: 0, temporary: 0 },
  ],
  fileBytes: 170 * GB,
  folders: [
    { id: "projects", name: "Projects", bytes: 62 * GB },
    { id: "movies", name: "Movies", bytes: 45 * GB },
    { id: "downloads", name: "Downloads", bytes: 33 * GB },
    { id: "documents", name: "Documents", bytes: 30 * GB },
  ],
  files: [
    { id: "studio", name: "Studio renders.zip", folderId: "projects", folder: "Projects/Studio", bytes: 34 * GB, logicalSize: 34 * GB },
    { id: "coast", name: "Coastal walk.mov", folderId: "movies", folder: "Movies", bytes: 31 * GB, logicalSize: 31 * GB },
    { id: "disk", name: "Test machine.img", folderId: "projects", folder: "Projects/Virtual machines", bytes: 28 * GB, logicalSize: 120 * GB },
    { id: "footage", name: "Footage.zip", folderId: "downloads", folder: "Downloads", bytes: 24 * GB, logicalSize: 24 * GB },
    { id: "session", name: "Sessions.zip", folderId: "documents", folder: "Documents/Audio", bytes: 20 * GB, logicalSize: 20 * GB },
    { id: "edits", name: "Coastal walk.mov", folderId: "movies", folder: "Movies/Exports", bytes: 14 * GB, logicalSize: 14 * GB },
    { id: "garden", name: "Garden renders.zip", folderId: "downloads", folder: "Downloads", bytes: 9 * GB, logicalSize: 9 * GB },
    { id: "audio", name: "Field recordings.zip", folderId: "documents", folder: "Documents/Audio", bytes: 7 * GB, logicalSize: 7 * GB },
    { id: "scan", name: "Book scans.zip", folderId: "documents", folder: "Documents/Archive", bytes: 3 * GB, logicalSize: 3 * GB },
  ],
  sharedRuntimes: 12 * GB,
  system: 24 * GB,
  reserve: 8 * GB,
  others: { total: 60 * GB, accounts: undefined },
};

const INDIVIDUAL: StorageReport = {
  ...REPORT,
  others: {
    total: 60 * GB,
    accounts: [
      { id: "partner", label: "Partner", bytes: 42 * GB },
      { id: "child", label: "Child", bytes: 18 * GB },
    ],
  },
};

const SINGLE: StorageReport = {
  ...REPORT,
  account: { ...REPORT.account, capacity: 458 * GB, free: 224 * GB, shared: 0 },
  sharedPool: 0,
  others: undefined,
};

const PARTIAL: StorageReport = {
  ...REPORT,
  account: {
    ...REPORT.account, shared: undefined, appData: undefined,
  },
  sharedPool: undefined, programBytes: undefined,
  apps: [
    { id: "photos", name: "Photo Editor", isInstalled: true, bytes: 20 * GB, program: undefined, data: 17 * GB, cache: 2 * GB, temporary: GB },
    { id: "music", name: "Music Player", isInstalled: true, bytes: 16 * GB, program: 2 * GB, data: 14 * GB, cache: 2 * GB, temporary: 0 },
    { id: "calls", name: "Video Calls", isInstalled: true, bytes: undefined, program: 2 * GB, data: 5 * GB, cache: undefined, temporary: 0 },
  ],
  sharedRuntimes: undefined, system: undefined, reserve: undefined,
  others: { total: undefined, accounts: undefined },
};

// Little room left, with nothing left to grow into. Downloads is what differs between the readings.
const lowReport = (base: StorageReport, free: number, folders: readonly [number, number, number]): StorageReport => {
  const [projects, movies, documents] = folders;
  const outside = base.system! + base.reserve! + base.programBytes! + base.sharedRuntimes! + base.account.appData! + (base.others?.total ?? 0);
  const fileBytes = base.diskCapacity - outside - free;
  const used = base.account.appData! + fileBytes;
  return {
    ...base,
    account: { ...base.account, capacity: used + free, used, free, shared: 0 },
    sharedPool: 0,
    fileBytes,
    folders: [
      { id: "projects", name: "Projects", bytes: projects },
      { id: "movies", name: "Movies", bytes: movies },
      { id: "downloads", name: "Downloads", bytes: fileBytes - projects - movies - documents },
      { id: "documents", name: "Documents", bytes: documents },
    ],
  };
};

const ALONE = [150 * GB, 121_600_000_000, 49 * GB] as const;
const SHARING = [130 * GB, 110 * GB, 47 * GB] as const;
const LOW = lowReport(SINGLE, 7_400_000_000, ALONE);
const ALMOST_FULL = lowReport(SINGLE, 1_300_000_000, ALONE);

const REPORTS = {
  one: { much: SINGLE, low: LOW, full: ALMOST_FULL },
  several: {
    much: INDIVIDUAL,
    low: lowReport(INDIVIDUAL, 7_400_000_000, SHARING),
    full: lowReport(INDIVIDUAL, 1_300_000_000, SHARING),
  },
} as const;

type Space = keyof typeof REPORTS.one;
type People = keyof typeof REPORTS;

//
// Props.
//

interface StorageWindowProps {
  /** "measuring" is a reading still under way. */
  readonly report: StorageReport | "measuring";
  /** The free space is read apart from the sizes, so it can be known while they are measured. */
  readonly free: number | undefined;
  readonly area: string;
  readonly children?: ReactNode;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-3
  items-start
`;

const Controls = tiwi(Row)`
  gap-3
  items-center
`;

//
// Component.
//

const StorageWindow: FC<StorageWindowProps> = props => {
  const { report, free, area, children } = props;
  return (
    <Page role="none">
      {children}
      <Fakes fakes={[fake(useStorage, () => ({
        report: report === "measuring" ? undefined : report,
        isMeasuring: report === "measuring",
        free,
      }))]}>
        <Settings structure="rooms" initialPlace={{ area }} testID="settings" />
      </Fakes>
    </Page>
  );
};

const TryIt: FC = () => {
  const [space, setSpace] = useState<Space>("much");
  const [people, setPeople] = useState<People>("one");
  const report = REPORTS[people][space];
  return (
    <StorageWindow report={report} free={report.account.free} area="network">
      <Controls role="none">
        <SegmentedControl label="Free space" value={space} testID="try-space" onChange={setSpace}
          options={[{ value: "much", label: "Plenty Free" }, { value: "low", label: "7.4 GB Free" }, { value: "full", label: "1.3 GB Free" }]} />
        <SegmentedControl label="People on this computer" value={people} testID="try-people" onChange={setPeople}
          options={[{ value: "one", label: "One Person" }, { value: "several", label: "Several People" }]} />
      </Controls>
    </StorageWindow>
  );
};

//
// Entries.
//

const OPTIONS = { group: "Apps/Settings", size: [1028, 728], padding: 24, background: "sunken" } as const;

const onStorage = (name: string, report: StorageReport | "measuring", free: number) =>
  entry(name, () => <StorageWindow report={report} free={free} area="storage" />, OPTIONS);

export const Try = entry("Storage: Try it", () => <TryIt />, { ...OPTIONS, size: [1028, 768] });
export const SpaceLow = onStorage("Storage: space is low", LOW, LOW.account.free);
export const SpaceOut = onStorage("Storage: the disk is almost full", ALMOST_FULL, ALMOST_FULL.account.free);
export const Single = onStorage("Storage: one person", SINGLE, SINGLE.account.free);
export const Measuring = onStorage("Storage: while measuring", "measuring", SINGLE.account.free);
export const Partial = onStorage("Storage: missing figures", PARTIAL, PARTIAL.account.free);
// This round only: a picture of the desktop's own notification, from its branch (T3118). The canvas runs in kit/.
export const Notification = entry("Storage: the notification", () => (
  <Image source={{ path: resolve("../apps/settings/preview/lowSpaceNotification.png") }} label="The notification, light and dark" style={{ w: 856, h: 288 }} />
), { group: "Apps/Settings", size: [856, 288], padding: 0 });
