// The Files prototype on the canvas: the window at a realistic size on its fixture disk, the
// folder of 10,000 photos, an empty folder and a search with no matches, and the bottom bars put
// to the owner. Each entry gets a fresh database from the fixture when it is opened.
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { tiwi } from "@rouge-kit/style";
import { Files, type FilesNavigation } from "./Files.tsx";
import { CAMERA_ROLL, DROP_BOX, FIXTURE, NOW, PLACES } from "./fixture.ts";
import { Looks, LOOKS_NOTE, LookSwitches, useLooks } from "../materials/looks.tsx";

const Note = tiwi.text`text-xs text-tertiary whitespace-normal`;
const Caption = tiwi.text`text-xs text-secondary`;
const GROUP = "Prototypes/Files";

const FAKE = "What is fake: the disk is a fixture database (a few hundred files in nested folders and a folder of 10,000 photos), read through live queries; the time is fixed; opening a file, the share menu's targets and the free space are not real; the Icons, Columns and Gallery views are not built (disabled); a new folder is not put into renaming (the table has no editable cell yet).";

// The canvas's switch (`navigation`): Back and Forward as two buttons (the default) or joined in
// one shape with a separator (JoinedButtons, T126; the owner: "Not always, but sometimes").
function MainWindow() {
  const k = useKnobs({ navigation: knob<FilesNavigation>("separate", ["separate", "joined"]) });
  return <Files navigation={k.navigation} />;
}

// The selection switches of T127 (materials/looks.tsx) over the window: Today by default.
export const Main = entry("Files", () => {
  const looks = useLooks();
  return (
    <view className="flex flex-col gap-3">
      <LookSwitches looks={looks} testID="files-looks" />
      <Looks looks={looks}><MainWindow /></Looks>
      <Note className="w-[980px]">{`Try: a place in the sidebar; a double click on a folder, or Ctrl+Down (Command on a Mac), to open it, Ctrl+Up for the enclosing folder; Back and Forward (Ctrl+[ and Ctrl+]), which keep each folder's selection; a header to sort; the search field, which filters the folder as you type; New Folder (Ctrl+Shift+N), which adds a row through the database. ${FAKE}`}</Note>
      <Note className="w-[980px]">{LOOKS_NOTE}</Note>
    </view>
  );
}, { group: GROUP, size: [1028, 888], padding: 24, background: "sunken", db: FIXTURE, now: NOW });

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

export const Layouts = entry("Files: window layout (compare)", () => (
  <view className="flex flex-col gap-3">
    <Note className="w-[1856px]">The window's layout. Unified (the default now, after the reference app): one background, the chrome tone, behind the toolbar and the sidebar, no line under the toolbar, the content on a card inset 8 at the right and the bottom, its corner 10, concentric with the window's 18, with a hairline. Divided: the toolbar over a line, the sidebar on its own background beside a line. The windows are 96 apart so that one's shadow does not fall on the other.</Note>
    <view className="flex flex-row gap-24">
      <view className="flex flex-col gap-1.5"><Caption>Unified</Caption><Files width={880} height={520} testID="files-unified" /></view>
      <view className="flex flex-col gap-1.5"><Caption>Divided</Caption><Files width={880} height={520} layout="divided" testID="files-divided" /></view>
    </view>
  </view>
), { group: GROUP, size: [1904, 640], padding: 24, background: "sunken", db: FIXTURE, now: NOW });

export const Tones = entry("Files: unified tone (compare)", () => (
  <view className="flex flex-col gap-3">
    <Note className="w-[1856px]">For the owner to choose: the unified layout's background, behind the toolbar and the sidebar. The reference app has a translucent gray material there; we have none yet, so it is a tone of its own. Chosen (the default): the chrome tone, #ececec in light (#262626 in dark, as before), with a 0.5 pt line-1 hairline round the card. Then the lighter surface-3 (#f5f5f5, dark #2b2b2b) with the hairline, and the chosen tone without the hairline. The windows are 96 apart so that one's shadow does not fall on another.</Note>
    <view className="flex flex-row gap-24">
      <view className="flex flex-col gap-1.5"><Caption>Chrome tone, hairline (default)</Caption><Files width={880} height={360} testID="files-tone-chrome" /></view>
      <view className="flex flex-col gap-1.5"><Caption>Surface-3, hairline</Caption><Files width={880} height={360} chromePreview="surface-3" testID="files-tone-surface3" /></view>
    </view>
    <view className="flex flex-row gap-24 pt-16">
      <view className="flex flex-col gap-1.5"><Caption>Chrome tone, no hairline</Caption><Files width={880} height={360} chromePreview="no-card-line" testID="files-tone-noline" /></view>
    </view>
  </view>
), { group: GROUP, size: [1904, 1000], padding: 24, background: "sunken", db: FIXTURE, now: NOW });

export const Navigation = entry("Files: Back and Forward joined (compare)", () => (
  <view className="flex flex-col gap-3">
    <Note className="w-[1856px]">For the owner to look at (T126): Back and Forward as two buttons, 4 apart (the default, as before), or joined in one shape with a short separator between them (JoinedButtons), as classic macOS toolbars grouped them. Each is still its own button and Tab stop; both are disabled until a folder has been opened (the Button entry "Joined buttons" shows them enabled, pressed and focused). The Files entry has the same choice as its navigation switch (a knob).</Note>
    <view className="flex flex-row gap-24">
      <view className="flex flex-col gap-1.5"><Caption>Separate (default)</Caption><Files width={880} height={300} testID="files-nav-separate" /></view>
      <view className="flex flex-col gap-1.5"><Caption>Joined</Caption><Files width={880} height={300} navigation="joined" start={PLACES.pictures} testID="files-nav-joined" /></view>
    </view>
  </view>
), { group: GROUP, size: [1904, 420], padding: 24, background: "sunken", db: FIXTURE, now: NOW });
