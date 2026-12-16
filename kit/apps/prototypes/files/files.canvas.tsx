// The Files prototype on the canvas: the window at a realistic size on its fixture disk, the
// folder of 10,000 photos, an empty folder and a search with no matches, and the bottom bars put
// to the owner. Each entry gets a fresh database from the fixture when it is opened.
import { entry } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Files } from "./Files.tsx";
import { CAMERA_ROLL, DROP_BOX, FIXTURE, NOW, PLACES } from "./fixture.ts";

const Note = tiwi.text`text-xs text-tertiary whitespace-normal`;
const Caption = tiwi.text`text-xs text-secondary`;
const GROUP = "Prototypes/Files";

const FAKE = "What is fake: the disk is a fixture database (a few hundred files in nested folders and a folder of 10,000 photos), read through live queries; the time is fixed; opening a file, the share menu's targets and the free space are not real; the Icons, Columns and Gallery views are not built (disabled); a new folder is not put into renaming (the table has no editable cell yet).";

export const Main = entry("Files", () => (
  <view className="flex flex-col gap-3">
    <Files />
    <Note className="w-[980px]">{`Try: a place in the sidebar; a double click on a folder, or Ctrl+Down (Command on a Mac), to open it, Ctrl+Up for the enclosing folder; Back and Forward (Ctrl+[ and Ctrl+]), which keep each folder's selection; a header to sort; the search field, which filters the folder as you type; New Folder (Ctrl+Shift+N), which adds a row through the database. ${FAKE}`}</Note>
  </view>
), { group: GROUP, size: [1028, 768], padding: 24, background: "sunken", db: FIXTURE, now: NOW });

export const Photos = entry("Files: 10,000 photos", () => (
  <Files start={CAMERA_ROLL} initialSelection={[100003, 100004, 100005]} />
), { group: GROUP, size: [1028, 648], padding: 24, background: "sunken", db: FIXTURE, now: NOW });

export const Empty = entry("Files: an empty folder, a search with no matches", () => (
  <view className="flex flex-col gap-12">
    <Files start={DROP_BOX} height={300} testID="files-empty" />
    <Files start={PLACES.documents} height={300} initialSearch="zebra" testID="files-nomatch" />
  </view>
), { group: GROUP, size: [1028, 696], padding: 24, background: "sunken", db: FIXTURE, now: NOW });

export const Bars = entry("Files: path and status bars (compare)", () => (
  <view className="flex flex-col gap-3">
    <Note className="w-[1784px]">For the owner to choose. Finder of the AppKit years has a path bar (the folders down to this one; a double click opens one) and a status bar (the count and the free space), each turned on from the View menu and both off by default. Here: none (as Finder's default), the status bar, the path bar, and both. 24 pt each, 12 pt text, on the bar surface under a hairline (ours). With a status bar the toolbar's subtitle repeats the count; the plainest pairing is one or the other.</Note>
    <view className="flex flex-row gap-6">
      <view className="flex flex-col gap-1.5"><Caption>None</Caption><Files bars="none" width={880} height={330} initialSelection={[]} testID="files-none" /></view>
      <view className="flex flex-col gap-1.5"><Caption>Status bar</Caption><Files bars="status" width={880} height={330} testID="files-status" /></view>
    </view>
    <view className="flex flex-row gap-6">
      <view className="flex flex-col gap-1.5"><Caption>Path bar</Caption><Files bars="path" start={PLACES.pictures} width={880} height={330} testID="files-pathbar" /></view>
      <view className="flex flex-col gap-1.5"><Caption>Both</Caption><Files bars="both" start={PLACES.pictures} width={880} height={330} testID="files-both" /></view>
    </view>
  </view>
), { group: GROUP, size: [1832, 860], padding: 24, background: "sunken", db: FIXTURE, now: NOW });
