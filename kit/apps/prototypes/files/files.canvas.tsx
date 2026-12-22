// The Files prototype on the canvas: the window at a realistic size on its fixture disk, the
// folder of 10,000 photos, an empty folder and a search with no matches, and the bottom bars put
// to the owner. Each entry gets a fresh database from the fixture when it is opened. Back and
// Forward are joined in one shape (files.tsx; the owner, 2026-12-18, T184: "Let's used joined
// buttons in the file app for the back forward"), so the switch and the compare entry that put the
// two forms side by side (T126) are gone.
import { useState } from "react";
import { entry } from "@rouge-kit/canvas";
import { SegmentedControl } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { Files } from "./files.tsx";
import { CAMERA_ROLL, DROP_BOX, FIXTURE, NOW, PLACES } from "./fixture.ts";
import { LOOKS_NOTE, useLooks } from "../materials/look-choices.ts";
import { Looks } from "../materials/looks.tsx";
import { LookSwitches } from "../materials/lookSwitches.tsx";

//
// Constants.
//

const GROUP = "Prototypes/Files";

const FAKE = "What is fake: the disk is a fixture database (a few hundred files in nested folders and a folder of 10,000 photos), read through live queries; the time is fixed; opening a file, the share menu's targets and the free space are not real; the Icons, Columns and Gallery views are not built (disabled); a new folder is not put into renaming (the table has no editable cell yet).";

//
// Style.
//

// A note as wide as what it is under: one window, two side by side, or two 96 apart.
const Note = tiwi.text`
  text-xs
  text-tertiary
  whitespace-normal

  ${{
    width: {
      window: "w-[980px]",
      pair: "w-[1784px]",
      apart: "w-[1856px]",
    },
  }}
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

const Page = tiwi.view`
  flex
  flex-col
  gap-3
`;

const Stacked = tiwi.view`
  flex
  flex-col
  gap-12
`;

const Pair = tiwi.view`
  flex
  flex-row
  gap-6
`;

// Windows 96 apart, so that one's shadow does not fall on the other; `below`, a row under another.
const Apart = tiwi.view`
  flex
  flex-row
  gap-24

  ${{
    below: "pt-16",
  }}
`;

const SwitchRow = tiwi.view`
  flex
  flex-row
`;

const Labelled = tiwi.view`
  flex
  flex-col
  gap-1.5
`;

//
// Entries.
//

// The selection switches of T127 (materials/look-choices.ts) over the window: Today by default.
export const Main = entry("Files", () => {
  const looks = useLooks();
  return (
    <Page>
      <LookSwitches looks={looks} testID="files-looks" />
      <Looks looks={looks}><Files /></Looks>
      <Note $width="window">{`Try: a place in the sidebar; a double click on a folder, or Ctrl+Down (Command on a Mac), to open it, Ctrl+Up for the enclosing folder; Back and Forward (Ctrl+[ and Ctrl+]), which keep each folder's selection; a header to sort; the search field, which filters the folder as you type; New Folder (Ctrl+Shift+N), which adds a row through the database. ${FAKE}`}</Note>
      <Note $width="window">{LOOKS_NOTE}</Note>
    </Page>
  );
}, { group: GROUP, size: [1028, 888], padding: 24, background: "sunken", db: FIXTURE, now: NOW });

export const Photos = entry("Files: 10,000 photos", () => (
  <Files start={CAMERA_ROLL} initialSelection={[100003, 100004, 100005]} />
), { group: GROUP, size: [1028, 648], padding: 24, background: "sunken", db: FIXTURE, now: NOW });

export const Empty = entry("Files: an empty folder, a search with no matches", () => (
  <Stacked>
    <Files start={DROP_BOX} height={300} testID="files-empty" />
    <Files start={PLACES.documents} height={300} initialSearch="zebra" testID="files-nomatch" />
  </Stacked>
), { group: GROUP, size: [1028, 696], padding: 24, background: "sunken", db: FIXTURE, now: NOW });

export const Bars = entry("Files: path and status bars (compare)", () => (
  <Page>
    <Note $width="pair">For the owner to choose. Finder of the AppKit years has a path bar (the folders down to this one; a double click opens one) and a status bar (the count and the free space), each turned on from the View menu and both off by default. Here: none (as Finder's default), the status bar, the path bar, and both. 24 pt each, 12 pt text, on the bar surface under a hairline (ours). With a status bar the toolbar's subtitle repeats the count; the plainest pairing is one or the other.</Note>
    <Pair>
      <Labelled><Caption>None</Caption><Files bars="none" width={880} height={330} initialSelection={[]} testID="files-none" /></Labelled>
      <Labelled><Caption>Status bar</Caption><Files bars="status" width={880} height={330} testID="files-status" /></Labelled>
    </Pair>
    <Pair>
      <Labelled><Caption>Path bar</Caption><Files bars="path" start={PLACES.pictures} width={880} height={330} testID="files-pathbar" /></Labelled>
      <Labelled><Caption>Both</Caption><Files bars="both" start={PLACES.pictures} width={880} height={330} testID="files-both" /></Labelled>
    </Pair>
  </Page>
), { group: GROUP, size: [1832, 860], padding: 24, background: "sunken", db: FIXTURE, now: NOW });

export const Layouts = entry("Files: window layout (compare)", () => (
  <Page>
    <Note $width="apart">The window's layout. Unified (the default now, after the reference app): one background, the chrome tone, behind the toolbar and the sidebar, no line under the toolbar, the content on a card inset 8 at the right and the bottom, its corner 10, concentric with the window's 18, with a hairline. Divided: the toolbar over a line, the sidebar on its own background beside a line. The windows are 96 apart so that one's shadow does not fall on the other.</Note>
    <Apart>
      <Labelled><Caption>Unified</Caption><Files width={880} height={520} testID="files-unified" /></Labelled>
      <Labelled><Caption>Divided</Caption><Files width={880} height={520} layout="divided" testID="files-divided" /></Labelled>
    </Apart>
  </Page>
), { group: GROUP, size: [1904, 640], padding: 24, background: "sunken", db: FIXTURE, now: NOW });

export const Tones = entry("Files: unified tone (compare)", () => (
  <Page>
    <Note $width="apart">For the owner to choose: the unified layout's background, behind the toolbar and the sidebar. The reference app has a translucent gray material there; we have none yet, so it is a tone of its own. Chosen (the default): the chrome tone, #ececec in light (#262626 in dark, as before), with a 0.5 pt line-1 hairline round the card. Then the lighter surface-3 (#f5f5f5, dark #2b2b2b) with the hairline, and the chosen tone without the hairline. The windows are 96 apart so that one's shadow does not fall on another.</Note>
    <Apart>
      <Labelled><Caption>Chrome tone, hairline (default)</Caption><Files width={880} height={360} testID="files-tone-chrome" /></Labelled>
      <Labelled><Caption>Surface-3, hairline</Caption><Files width={880} height={360} chromePreview="surface-3" testID="files-tone-surface3" /></Labelled>
    </Apart>
    <Apart $below>
      <Labelled><Caption>Chrome tone, no hairline</Caption><Files width={880} height={360} chromePreview="no-card-line" testID="files-tone-noline" /></Labelled>
    </Apart>
  </Page>
), { group: GROUP, size: [1904, 1000], padding: 24, background: "sunken", db: FIXTURE, now: NOW });


// The design round of T539 (under trial): every sidebar with the scroll fade, the pane's 4 points
// above the sidebar taken over by it (none: its rows start on the card's top line), against the
// sidebar as it was.
const FADE_TRIAL = [{ value: "fade", label: "Scroll fade" }, { value: "today", label: "Today" }];

export const SidebarFade = entry("Files: the sidebar's scroll fade (compare)", () => {
  const [look, setLook] = useState("fade");
  return (
    <Page>
      <SwitchRow>
        <SegmentedControl options={FADE_TRIAL} value={look} onChange={setLook} label="Sidebar" size="small" testID="files-fade-switch" />
      </SwitchRow>
      <Files start={PLACES.home} isSidebarFadeOff={look === "today"} testID="files-fade" />
      <Caption>The same window, shorter, so that the sidebar scrolls</Caption>
      <Files start={PLACES.home} isSidebarFadeOff={look === "today"} height={330} testID="files-fade-short" />
      <Note $width="window">{`Scroll fade: the sidebar's list starts on the content card's top line, its rows fading toward its ends (4 pt at rest at an end, growing as it scrolls away), its first section's title on that line with no room above (the scroll fade's values, T298), so the fade at rest lies over the title's empty top and Home, selected, is clear of it; at the end, its last row rests 8 pt above the window's bottom, on the card's bottom line. Today: the pane's 4 pt above the list, no fade. ${FAKE}`}</Note>
    </Page>
  );
}, { group: GROUP, size: [1028, 1120], padding: 24, background: "sunken", db: FIXTURE, now: NOW });
