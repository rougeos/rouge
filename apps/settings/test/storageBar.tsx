// The storage bar and its legend over made-up figures, for storageBar.py (T802).
import { Column } from "@rouge-kit/components";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { StorageCapacity } from "../src/storageCapacity.tsx";
import type { StorageReport } from "../src/useStorage.ts";

const GB = 1_000_000_000;
const REPORT: StorageReport = {
  diskCapacity: 512 * GB,
  account: { capacity: 314 * GB, used: 234 * GB, free: 80 * GB, shared: 84 * GB, appData: 64 * GB },
  sharedPool: 84 * GB,
  programBytes: 10 * GB,
  apps: [],
  fileBytes: 170 * GB,
  folders: [
    { id: "projects", name: "Projects", bytes: 62 * GB },
    { id: "movies", name: "Movies", bytes: 45 * GB },
    { id: "downloads", name: "Downloads", bytes: 33 * GB },
    { id: "documents", name: "Documents", bytes: 30 * GB },
  ],
  files: [],
  sharedRuntimes: 12 * GB,
  system: 24 * GB,
  reserve: 8 * GB,
  others: { total: 60 * GB, accounts: undefined },
};

const Page = tiwi(Column)`
  w-[620px]
  p-6
  bg-window-content
`;

render(
  <Page role="none">
    <StorageCapacity report={REPORT} testID="storage" />
  </Page>,
);
