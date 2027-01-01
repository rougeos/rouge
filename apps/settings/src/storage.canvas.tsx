// The Storage pane at the width of T372's page, without a second Settings window.
// All measurements and names are invented. Nothing reads a disk or launches Files.
import { resolve } from "node:path";
import { useRef, useState, type FC } from "react";
import { entry, useKnobs } from "@rouge-kit/canvas";
import { Column, IconButton, Row } from "@rouge-kit/components";
import { chevronLeft } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { fake, Fakes, Image } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { StorageBreakdown, type StoragePage } from "./storageBreakdown.tsx";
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

// One person with little room left. Downloads is what differs between the two readings.
const lowReport = (free: number, downloads: number): StorageReport => ({
  ...SINGLE,
  account: { ...SINGLE.account, used: SINGLE.account.capacity - free, free },
  fileBytes: 320_600_000_000 + downloads,
  folders: [
    { id: "projects", name: "Projects", bytes: 150 * GB },
    { id: "movies", name: "Movies", bytes: 121_600_000_000 },
    { id: "downloads", name: "Downloads", bytes: downloads },
    { id: "documents", name: "Documents", bytes: 49 * GB },
  ],
});

const LOW = lowReport(7_400_000_000, 66_000_000_000);
const ALMOST_FULL = lowReport(1_200_000_000, 72_200_000_000);

//
// Props.
//

interface StoragePreviewProps {
  readonly defaultPage: StoragePage;
}

//
// Style.
//

const Pane = tiwi(Column)`
  w-full
  h-full
  bg-window-content
`;

const Header = tiwi(Row)`
  h-10
  px-4
  gap-1
  items-center
  shrink-0
`;

const Title = tiwi.text`
  text-xs
  font-semibold
  text-primary
`;

const Scroll = tiwi.scroll`
  grow
  min-h-0
  w-full
`;

const Page = tiwi(Column)`
  w-full
  max-w-[620px]
  self-center
  px-6
  pt-2
  pb-8
`;

//
// Component.
//

const StoragePreview: FC<StoragePreviewProps> = props => {
  const { defaultPage } = props;
  const { report } = useStorage();
  const [path, setPath] = useState<StoragePage[]>(defaultPage.kind === "overview"
    ? [defaultPage] : [{ kind: "overview" }, defaultPage]);
  const scroll = useRef(0);
  const [overviewOffset, setOverviewOffset] = useState(0);
  const page = path.at(-1)!;
  const title = page.kind === "app" ? report?.apps.find(app => app.id === page.id)?.name ?? t`App`
    : page.kind === "files" ? report?.folders.find(folder => folder.id === page.folderId)?.name ?? t`Your Files`
    : page.kind === "apps" ? t`Apps` : t`Storage`;

  return (
    <Pane role="none">
      <Header role="none">
        {page.kind !== "overview" && (
          <IconButton label={path.at(-2)?.kind === "apps" ? t`Back to Apps` : t`Back to Storage`}
            icon={chevronLeft} testID="storage-back" onPress={() => setPath(path.slice(0, -1))} />
        )}
        <Title role="heading">{title}</Title>
      </Header>
      <Scroll key={page.kind} role="none"
        initialScroll={page.kind === "overview" ? { offset: overviewOffset } : "start"}
        onScroll={page.kind === "overview" ? point => { scroll.current = point.y; } : undefined}>
        <Page role="none">
          <StorageBreakdown page={page} testID="storage" onOpen={next => {
            if (page.kind === "overview") {
              setOverviewOffset(scroll.current);
            }
            setPath([...path, next]);
          }} />
        </Page>
      </Scroll>
    </Pane>
  );
};

//
// Entries.
//

const sample = (name: string, page: StoragePage, report: StorageReport | "measuring" | undefined, height: number, width = 620) =>
  entry(name, () => (
    <Fakes fakes={[fake(useStorage, () => ({
      report: report === "measuring" ? undefined : report,
      isMeasuring: report === "measuring",
      free: report === "measuring" ? undefined : report?.account.free,
    }))]}>
      <StoragePreview defaultPage={page} />
    </Fakes>
  ), { group: "Apps/Settings", size: [width, height], padding: 0 });

// The free space is read apart from the sizes, so the notice stands while they are measured.
const Low: FC = () => {
  const { isMeasuring } = useKnobs({ isMeasuring: false });
  return (
    <Fakes fakes={[fake(useStorage, () => ({
      report: isMeasuring ? undefined : LOW,
      isMeasuring,
      free: LOW.account.free,
    }))]}>
      <StoragePreview defaultPage={{ kind: "overview" }} />
    </Fakes>
  );
};

export const Storage = sample("Storage", { kind: "overview" }, REPORT, 785);
export const Compact = sample("Storage in a small window", { kind: "overview" }, REPORT, 660, 470);
export const People = sample("Storage with account totals", { kind: "overview" }, INDIVIDUAL, 825);
export const Single = sample("Storage for one person", { kind: "overview" }, SINGLE, 785);
export const Measuring = sample("Storage while measuring", { kind: "overview" }, "measuring", 260);
export const Apps = sample("Storage by app", { kind: "apps" }, REPORT, 440);
export const App = sample("Storage in an app", { kind: "app", id: "photos" }, REPORT, 360);
export const Kept = sample("Storage after removing an app", { kind: "app", id: "maps" }, REPORT, 360);
export const Files = sample("Storage by file", { kind: "files" }, REPORT, 540);
export const Projects = sample("Storage in Projects", { kind: "files", folderId: "projects" }, REPORT, 290);
export const Partial = sample("Storage with missing figures", { kind: "overview" }, PARTIAL, 760);
export const Unavailable = sample("Storage unavailable", { kind: "overview" }, undefined, 260);
export const SpaceLow = entry("Storage when space is low", () => <Low />, { group: "Apps/Settings", size: [620, 785], padding: 0 });
export const SpaceOut = sample("Storage when the disk is almost full", { kind: "overview" }, ALMOST_FULL, 785);
// This round only: a picture of the desktop's own notification, from its branch (T3118). The canvas runs in kit/.
export const Notification = entry("The notification when space is low", () => (
  <Image source={{ path: resolve("../apps/settings/preview/lowSpaceNotification.png") }} label="The notification, light and dark" style={{ w: 856, h: 288 }} />
), { group: "Apps/Settings", size: [856, 288], padding: 0 });
