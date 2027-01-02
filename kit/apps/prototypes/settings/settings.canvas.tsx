// The Settings prototype on the canvas (T372): the first screens in the leading organization; the
// candidate organizations and the reference, each with the test's verdict; search; the area icons. The
// design is in AREAS.md beside this file.
import { entry } from "@rouge-kit/canvas";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Icon, Section, SegmentedControl } from "@rouge-kit/components";
import { useState, type FC } from "react";
import { SETTINGS, THINGS, type Hue, type ThingId } from "./catalog.ts";
import { STRUCTURES, type PageLayout, type StructureId } from "./structures.ts";
import { verdictOf } from "./test-list.ts";
import { LAPTOP_BATTERY, useBatteryStatus } from "./useBatteryStatus.ts";
import { THREE_SCREENS, TWO_SCREENS, useConnectedScreens } from "./useScreens.ts";
import { COMPUTER, useSystem, type AppUpdatesState } from "./useSystem.ts";
import { useSettingValues } from "./useSettingValues.ts";
import { AreaTile } from "./areaTile.tsx";
import { SettingRow } from "./settingRow.tsx";
import { Settings } from "./settings.tsx";
import type { Place } from "./usePagePlace.ts";

//
// Constants.
//

const GROUP = "Prototypes/Settings";

// Two windows side by side: their width, their height, and a tall page's.
const W = 880, H = 700, TALL = 900;

const FAKE = "What is fake: every value starts from a made-up laptop and lives in memory. Rows that go to a page not drawn yet (a network's details, keyboard shortcuts, learned words) do nothing, and nothing is applied to the system.";

const CAVEAT = "The look-words and the areas were written by the same agent, so a low count here is partly by construction: it needs a hallway test with people. The reference's steps are understated (our panes are flatter than its tabs and sheets).";

const verdictText = (id: StructureId) => {
  const v = verdictOf(STRUCTURES[id]);
  return `The test (AREAS.md): ${v.count} things people open Settings for, without search. Steps in all ${v.steps} (mean ${(v.steps / v.count).toFixed(2)}), within one step ${v.withinOne}, wrong first look ${v.wrong}, no obvious place ${v.none}. ${CAVEAT}`;
};

// An update ready to restart, and a backup that did not finish.
const NEEDS_A_LOOK: readonly Fake[] = [
  fake(useSystem, () => ({
    ...COMPUTER,
    update: { ...COMPUTER.update, state: "ready", newVersion: "1.5" },
    backup: { ...COMPUTER.backup, state: "failed", reason: "Backup Drive was not connected." },
  })),
];

// What is worth typing, by the rule each shows (AREAS.md, "Search").
const WORDS: readonly { readonly rule: string; readonly words: readonly string[] }[] = [
  { rule: "A setting by its name", words: ["brightness"] },
  { rule: "Your word for what we call otherwise", words: ["wifi", "resolution", "dark mode", "uninstall"] },
  { rule: "A device or an app by its name", words: ["headphones", "browser"] },
  { rule: "With a typing error", words: ["blutooth"] },
  { rule: "A page", words: ["appearance"] },
  { rule: "Several words, in any order", words: ["size text"] },
  { rule: "Nothing found", words: ["fax"] },
];

const STATES = [
  { id: "typing", caption: "1. While typing: “bri”", query: "bri" },
  { id: "none", caption: "2. Nothing found", query: "fax" },
  { id: "german", caption: "3. A German word: “Hintergrund”", query: "Hintergrund" },
  { id: "slip", caption: "4. A typing error: “blutooth”", query: "blutooth" },
];

//
// Style.
//

const Words = tiwi.view`
  flex
  flex-col
  gap-3
  w-[280px]
`;

const Rule = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

const Chips = tiwi.view`
  flex
  flex-row
  flex-wrap
  gap-1.5
`;

const Page = tiwi.view`
  flex
  flex-col
  gap-3
`;

const Apart = tiwi.view`
  flex
  flex-row
  gap-24
`;

const Beside = tiwi.view`
  flex
  flex-row
  gap-4
`;

const Labelled = tiwi.view`
  flex
  flex-col
  gap-1.5
`;

const Grid = tiwi.view`
  flex
  flex-row
  flex-wrap
  gap-12
  w-[1808px]
`;

const States = tiwi.view`
  flex
  flex-col
  gap-6
  w-[572px]
`;

const Caption = tiwi.text`
  text-xs
  font-semibold
  text-primary
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal

  ${{
    width: {
      window: "w-[980px]",
      half: "w-[880px]",
      apart: "w-[1808px]",
      swipes: "w-[1376px]",
      icons: "w-[900px]",
    },
  }}
`;

const IconRows = tiwi.view`
  flex
  flex-col
  gap-5
`;

const IconRow = tiwi.view`
  flex
  flex-row
  items-center
  gap-4
`;

const RowLabel = tiwi.text`
  w-[180px]
  text-xs
  text-primary
  whitespace-normal
`;

const Plain = tiwi.view`
  flex
  items-center
  justify-center
  size-5
  text-primary
`;

const Colored = tiwi.view`
  flex
  items-center
  justify-center
  size-5

  ${{
    hue: {
      red: "text-[#D33A3C]",
      orange: "text-[#EF6C05]",
      amber: "text-[#E39A01]",
      green: "text-[#07A75D]",
      sea: "text-[#0C9C83]",
      cyan: "text-[#029EB0]",
      sky: "text-[#0A9AD7]",
      blue: "text-[#2D54D3]",
      indigo: "text-[#6047C8]",
      violet: "text-[#8F45C0]",
      pink: "text-[#D3407E]",
      silver: "text-[#7E858E]",
      graphite: "text-[#2A2E36]",
    },
  }}
`;

//
// Entries.
//

const Candidate: FC<{ readonly id: StructureId; readonly note: string }> = props => {
  const { id, note } = props;
  return (
    <Page>
      <Settings structure={id} testID={`settings-${id}`} />
      <Note $width="window">{`${note} ${verdictText(id)} ${FAKE}`}</Note>
    </Page>
  );
};

const SIZE: [number, number] = [1028, 840];
const OPTIONS = { group: GROUP, size: SIZE, padding: 24, background: "sunken" } as const;

// The owner on iteration 7: "I'm not yet convinced that having the different sections on top of each
// other in the same page that scroll is the way to do. Propose other options side by side (maybe
// tabs)." The same areas and the same settings, four ways.
const LAYOUTS: readonly { readonly layout: PageLayout; readonly caption: string; readonly note: string }[] = [
  { layout: "tabs", caption: "A. Tabs (the lead: every other page here uses it)", note: "One part at a time, the others always in sight above it. Each page is short, has one size of title, and can end in a list. The first tab is the one people open the area for." },
  { layout: "page", caption: "B. One page, with bigger titles", note: "Everything is there by scrolling, and nothing says what is below. It needs two sizes of titles, and a list without an end can come before other sections (Wi-Fi's networks, before Other Connections)." },
  { layout: "sidebar", caption: "C. In the sidebar, under the area", note: "The open area's parts are rows under it: one list to look in. The rows below move down when an area opens, and up when it closes." },
  { layout: "rows", caption: "D. Rows that go in", note: "The area is a short list of its parts, each with how it stands now, and Back returns. The calmest first look, and one more press for everything in it." },
];

const layoutText = (layout: PageLayout) => {
  const v = verdictOf(STRUCTURES.rooms, layout);
  return `Of the ${v.count} things people open Settings for, ${v.withinOne} are one press away, with ${v.steps} presses for all of them.`;
};

export const Layouts = entry("Settings: tabs, and three other ways (compare)", () => (
  <Page>
    <Grid>
      {LAYOUTS.map(({ layout, caption, note }) => (
        <Labelled key={layout}><Caption>{caption}</Caption>
          <Settings structure="rooms" layout={layout} initialPlace={{ area: "look" }} width={880} height={540} testID={`settings-layout-${layout}`} />
          <Note $width="half">{`${note} ${layoutText(layout)}`}</Note>
        </Labelled>
      ))}
    </Grid>
    <Note $width="apart">{`Each window is live: open Network, Battery, Agents or Account in each, and search in any of them. ${FAKE}`}</Note>
  </Page>
), { group: GROUP, size: [1856, 1340], padding: 24, background: "sunken" });

export const Rooms = entry("Settings: one subject an area", () => (
  <Candidate id="rooms" note="Leading candidate. Your own account first, then fifteen more areas, one subject each, named with one word wherever one says it all. An area of several parts has a tab for each. Search first: type anywhere, with nothing clicked (try “dark”, “bigger text”, “mouse speed”, “rollback”), Return opens the first result with the setting marked." />
), OPTIONS);

export const Home = entry("Settings: home first", () => (
  <Candidate id="home" note="Home and search are one surface: the page opens on what is used every day, live, and what needs a look. Typing anywhere turns it into results. The same areas below, as tiles to go into, with Back." />
), OPTIONS);

export const Intents = entry("Settings: by what you want to do", () => (
  <Candidate id="intents" note="Areas named by the goal (Connect, See & Hear, Type & Point, Keep Safe) rather than by the thing. Each row says what is inside it." />
), OPTIONS);

export const Reference = entry("Settings: as macOS does it (reference)", () => (
  <Candidate id="reference" note="The reference to beat, not a candidate: macOS's own organization (its pane names, General's sub-pages) filled with our settings, so the test compares organizations, not contents." />
), OPTIONS);

// Search (T3206): the window of the design, at its own size.
const SearchTry: FC = () => {
  const [typed, setTyped] = useState("");
  // The same word pressed again starts the window over too.
  const [round, setRound] = useState(0);
  return (
    <Page>
      <Beside>
        <Settings key={round} structure="rooms" initialQuery={typed} width={680} height={600} testID="settings-search-try" />
        <Words role="group" aria-label="Words to try">
          <Caption>Words to try</Caption>
          <Rule>Press one to fill the field, or type your own.</Rule>
          {WORDS.map(({ rule, words }) => (
            <Labelled key={rule}>
              <Rule>{rule}</Rule>
              <Chips role="none">
                {words.map((word) => (
                  <Button key={word} size="small" testID={`settings-search-word-${word}`} onPress={() => { setTyped(word); setRound(round + 1); }}>{word}</Button>
                ))}
              </Chips>
            </Labelled>
          ))}
        </Words>
      </Beside>
      <Note $width="window">{`Type anywhere in the window. The arrows move between results, Return opens the marked one, Escape clears. ${FAKE}`}</Note>
    </Page>
  );
};

export const Search = entry("Settings: search, try it", () => <SearchTry />, { group: GROUP, size: [1040, 690], padding: 24, background: "sunken" });

export const SearchPress = entry("Settings: search, what pressing a result does", () => (
  <Page>
    <Beside>
      <Labelled><Caption>A. A result goes to its row, and marks it</Caption><Settings structure="rooms" initialQuery="night" resultPress="goes" width={680} height={600} testID="settings-search-goes" /></Labelled>
      <Labelled><Caption>B. A switch or a choice is changed in the result; the rest of the row goes there</Caption><Settings structure="rooms" initialQuery="night" width={680} height={600} testID="settings-search-changes" /></Labelled>
    </Beside>
    <Note $width="swipes">{`I would take B: what a person searches for is most often a switch or a choice, and changing it where it is found saves a trip, while pressing anywhere else on the row still shows where it lives. Both windows are live. ${FAKE}`}</Note>
  </Page>
), { group: GROUP, size: [1424, 700], padding: 24, background: "sunken" });

export const SearchStates = entry("Settings: search, the states", () => (
  <Page>
    {[STATES.slice(0, 2), STATES.slice(2)].map((row) => (
      <Beside key={row[0]!.id}>
        {row.map(({ caption, query, id }) => (
          <Labelled key={id}><Caption>{caption}</Caption><Settings structure="rooms" initialQuery={query} width={680} height={600} testID={`settings-search-${id}`} /></Labelled>
        ))}
      </Beside>
    ))}
  </Page>
), { group: GROUP, size: [1424, 1300], padding: 24, background: "sunken" });

export const Icons = entry("Settings: area icons (compare)", () => (
  <Page>
    <IconRows>
      <IconRow><RowLabel>A. White solid glyph on a colored tile (the lead)</RowLabel>{THINGS.map((t) => <AreaTile key={t.id} icon={t.icon} hue={t.hue} size="medium" />)}</IconRow>
      <IconRow><RowLabel>A, at sidebar size</RowLabel>{THINGS.map((t) => <AreaTile key={t.id} icon={t.icon} hue={t.hue} size="small" />)}</IconRow>
      <IconRow><RowLabel>A, at page size</RowLabel>{THINGS.slice(0, 13).map((t) => <AreaTile key={t.id} icon={t.icon} hue={t.hue} size="large" />)}</IconRow>
      <IconRow><RowLabel>B. Line glyph in the text color, no tile</RowLabel>{THINGS.map((t) => <Plain key={t.id} role="none"><Icon icon={t.icon} size={18} /></Plain>)}</IconRow>
      <IconRow><RowLabel>C. Line glyph in the area's color, no tile</RowLabel>{THINGS.map((t) => <Colored key={t.id} role="none" $hue={t.hue as Hue}><Icon icon={t.icon} size={18} /></Colored>)}</IconRow>
    </IconRows>
    <Note $width="icons">Areas' icons. A: the app icons' chosen direction made small: a white solid glyph on a tile of the area's color, lit from above, the app icons' palette. Solid glyphs: Wi-Fi is the icon every app shares, thirteen drawn for this by an outside drawing agent (Bluetooth, display, keyboard, trackpad, hand, drive, accessibility, backup, update, appearance, accounts, printer, power), and the rest are the icon set's own filled twins. Where neither exists the line glyph is used (VPN, Dock). B and C: the icon set's line glyphs, as GNOME and Windows draw theirs.</Note>
  </Page>
), { group: GROUP, size: [960, 420], padding: 24, background: "window" });

// The first screens, in the leading organization.
const screen = (title: string, area: string, note: string, fakes?: readonly Fake[]) => entry(`Settings: ${title}`, () => (
  <Page>
    {fakes ? <Fakes fakes={fakes}><Settings structure="rooms" initialPlace={{ area }} testID={`settings-${area}`} /></Fakes> : <Settings structure="rooms" initialPlace={{ area }} testID={`settings-${area}`} />}
    <Note $width="window">{`${note} ${FAKE}`}</Note>
  </Page>
), OPTIONS);

const pair = (title: string, note: string, windows: readonly { readonly caption: string; readonly area: string; readonly thing?: ThingId }[], height = H) => entry(`Settings: ${title}`, () => (
  <Page>
    <Grid>
      {windows.map(({ caption, area, thing }) => (
        <Labelled key={caption}><Caption>{caption}</Caption>
          <Settings structure="rooms" initialPlace={{ area, thing }} width={W} height={height} testID={`settings-${area}-${thing ?? "first"}`} />
        </Labelled>
      ))}
    </Grid>
    <Note $width="apart">{`${note} ${FAKE}`}</Note>
  </Page>
), { group: GROUP, size: [1856, (height + 60) * Math.ceil(windows.length / 2) + 90], padding: 24, background: "sunken" });

export const Account = pair("Account", "One area for you and for who else uses the computer: your name, password, signing in and, at the end, your internet accounts. The other users are on the second tab.", [
  { caption: "You, with Internet Accounts at the end", area: "you" }, { caption: "Other Users", area: "you", thing: "people" },
], 780);
export const Network = pair("Network", "Left: the row about sign-in pages is now “Help With Public Wi-Fi”. Right: the “private networks” row is now “Reach Your Devices From Anywhere” (not built, and not decided).", [
  { caption: "Wi-Fi", area: "network" }, { caption: "Other Connections", area: "network", thing: "network" },
]);
export const Devices = screen("Devices", "devices", "Bluetooth, then printers: adding one first, then the list.");
export const Appearance = screen("Appearance", "look", "Light, dark and automatic are three pictures of this desktop that share the whole width, with the wallpaper and the accent that are chosen: press another accent and all three follow. The wallpaper, and the Dock with windows, have their own tabs.");
export const Wallpaper = entry("Settings: Wallpaper", () => (
  <Page>
    <Apart>
      <Labelled><Caption>One picture for both, blurred on the lock screen</Caption>
        <Settings structure="rooms" initialPlace={{ area: "look", thing: "wallpaper" }} width={W} height={TALL} testID="settings-wallpaper" />
      </Labelled>
      <Labelled><Caption>The lock screen with a picture of its own, sharp</Caption>
        <Settings structure="rooms" initialPlace={{ area: "look", thing: "wallpaper" }} initialValues={{ "wallpaper.lock": false, "wallpaper.lockBlur": false, "wallpaper.lockPicker": "sea-and-sky-3" }} width={W} height={TALL} testID="settings-wallpaper-own" />
      </Labelled>
    </Apart>
    <Note $width="apart">{`Photos first, sorted by main color, then five drawn collections. Each is a row that scrolls sideways and fades where there is more. A press sets the picture at once. With a picture of its own for the lock screen, press Desktop or Lock Screen above to say which one the collections set. ${FAKE}`}</Note>
  </Page>
), { group: GROUP, size: [1904, 1040], padding: 24, background: "sunken" });
export const Sound = screen("Sound", "sound", "Where sound goes and how loud, then the same two for the microphone, in the same order, and then the alerts. Each section has its title.");
export const Notifications = screen("Notifications", "notifications", "Do Not Disturb, what every app follows, then each app: the list without an end is last.");
export const TypingPlaces = pair("Keyboard and Language & Time", "“Languages You Type In” is the last section of both pages: the same section, the same values.", [
  { caption: "Keyboard & Mouse, Keyboard", area: "input" }, { caption: "Language & Time, Language", area: "language" },
], TALL);
export const Apps = screen("Apps", "apps", "The installed apps first, alone on their tab. The default apps, updating apps by themselves and what opens at sign-in are on Defaults.");
export const Agents = screen("Agents", "agents", "What happens when you start one, then the accounts, with “Add” in their section. None of this is built yet.");
export const Privacy = screen("Privacy", "privacy", "What apps can use by kind (the same switches as an app's page: one truth, two ways in), the camera and microphone light that cannot be turned off, the encryption of your files, saved passwords, and whether the system is as it was made.");
export const AppDetail = entry("Settings: an app's page", () => (
  <Page>
    <Settings structure="rooms" initialPlace={{ area: "apps", app: "calls" }} testID="settings-app" />
    <Note $width="window">{`Everything about one app in one place: what it can use, whether it opens at sign-in, its size, and the actions that remove something, apart at the end. ${FAKE}`}</Note>
  </Page>
), OPTIONS);
// The computer as somebody who is no administrator has it.
const NOT_ADMINISTRATOR: readonly Fake[] = [
  fake(useSystem, () => ({
    ...COMPUTER,
    isAdministrator: false,
    update: { ...COMPUTER.update, state: "ready", newVersion: "1.5" },
  })),
];

const Updates: FC = () => {
  const [who, setWho] = useState("admin");
  return (
    <Page>
      <Labelled><Caption>Updates, here with one ready. Press who is signed in:</Caption>
        <SegmentedControl label="Signed in as" options={[{ value: "admin", label: "Administrator" }, { value: "other", label: "Not an Administrator" }]} value={who} testID="settings-updates-who" onChange={setWho} />
        <Fakes key={who} fakes={who === "admin" ? NEEDS_A_LOOK : NOT_ADMINISTRATOR}><Settings structure="rooms" initialPlace={{ area: "updates" }} width={W} height={H} testID="settings-updates" /></Fakes>
      </Labelled>
      <Note $width="window">{`Two tabs: Updates and System. Not an administrator: Update Channel is grayed, and resting the pointer on it says why. ${FAKE}`}</Note>
    </Page>
  );
};
export const Maintenance = entry("Settings: Maintenance", () => <Updates />, OPTIONS);

// One agent's page, a step in from the list on Agents' first tab (owner, 2026-12-31).
export const AgentsOne = entry("Settings: Agents, one agent", () => (
  <Page>
    <Apart>
      <Labelled><Caption>Paid as you go: what it spent, its own limit</Caption>
        <Settings structure="rooms" initialPlace={{ area: "agents", agent: "claude-work" }} width={W} height={H} testID="settings-agent-paid" />
      </Labelled>
      <Labelled><Caption>On a plan: how much is used, where to stop</Caption>
        <Settings structure="rooms" initialPlace={{ area: "agents", agent: "claude-personal" }} width={W} height={H} testID="settings-agent-plan" />
      </Labelled>
    </Apart>
    <Note $width="apart">{`Back returns to the list, the only one there is. ${FAKE}`}</Note>
  </Page>
), { group: GROUP, size: [1904, 840], padding: 24, background: "sunken" });

// The tabs over a long page, two ways to draw what is behind them (owner, 2026-12-31).
const TabsOver: FC = () => (
  <Page>
    <Apart>
      <Labelled><Caption>Scrolled: colored rows under the tabs</Caption>
        <Settings structure="rooms" initialPlace={{ area: "apps" }} initialScroll={90} width={W} height={320} testID="settings-tabs-apps" />
      </Labelled>
      <Labelled><Caption>Scrolled: a graph under the tabs</Caption>
        <Settings structure="rooms" initialPlace={{ area: "battery" }} initialScroll={300} width={W} height={440} testID="settings-tabs-battery" />
      </Labelled>
    </Apart>
    <Apart>
      <Labelled><Caption>At the top: nothing behind them</Caption>
        <Settings structure="rooms" initialPlace={{ area: "battery" }} width={W} height={440} testID="settings-tabs-top" />
      </Labelled>
      <Labelled><Caption>At the end: nothing fades at the bottom</Caption>
        <Settings structure="rooms" initialPlace={{ area: "battery" }} initialScroll={4000} width={W} height={440} testID="settings-tabs-end" />
      </Labelled>
    </Apart>
    <Note $width="apart">{`Scroll any of them. The blur is drawn in five steps, since the renderer has no blur that changes across an element. ${FAKE}`}</Note>
  </Page>
);
export const TabsOverLongPage = entry("Settings: tabs over a long page", () => <TabsOver />, { group: GROUP, size: [1904, 1080], padding: 24, background: "sunken" });

// Going from one page or tab to another (owner, 2026-12-31: "I like the the tabs width animate, but
// could we also blurfadecross the content?").
const ChangingPages: FC = () => (
  <Page>
    <Labelled><Caption>Go from Battery to Storage, then between its tabs</Caption>
      <Settings structure="rooms" initialPlace={{ area: "battery" }} width={W} height={H} testID="settings-changing" />
    </Labelled>
    <Note $width="window">{FAKE}</Note>
  </Page>
);
export const PagesChanging = entry("Settings: changing pages", () => <ChangingPages />, { group: GROUP, size: [1000, 880], padding: 24, background: "sunken" });

// The arrow beside the cover navigation (owner, 2027-01-02: "Side by side, let's also try the cover
// navigation. If it doesn't look good, we'll keep the side pill navigation.").
const SWIPED: readonly Place[] = [{ area: "sound" }, { area: "battery" }, { area: "look", thing: "wallpaper" }];
export const TwoSwipes = entry("Settings: two ways to swipe back", () => (
  <Page>
    <Beside>
      {(["arrow", "cover"] as const).map((look) => (
        <Labelled key={look}><Caption>{look === "arrow" ? "Arrow" : "Cover"}</Caption>
          <Settings structure="rooms" swipeLook={look} initialPlaces={SWIPED} initialAt={1} initialSidebarWidth={188} width={680} height={600} testID={`settings-swipe-${look}`} />
        </Labelled>
      ))}
    </Beside>
    <Note $width="swipes">{`Swipe with two fingers sideways over a page: right goes back, left goes forward, and it counts when you lift. Each opens on Battery, with Sound behind it and Appearance's wallpapers ahead; the wallpaper row scrolls first. In dark, the page that slides has the thin line a window has at its edge. ${FAKE}`}</Note>
  </Page>
), { group: GROUP, size: [1408, 720], padding: 16, background: "sunken" });

export const Storage = screen("Storage", "storage", "Your files and where they are kept: the space left, and on its own tab the backup, as simple as Time Machine, with file history on this disk said plainly not to be a backup.", NEEDS_A_LOOK);
export const Battery = screen("Battery", "battery", "How it stands now, the power mode, its level over the last 24 hours or 10 days with the time the screen was on, what the last sleep used, and the apps that used it at the end. Health and sleep each have a tab.");
export const Accessibility = screen("Accessibility", "accessibility", "By what a person needs: seeing, hearing, moving.");

export const Backup = entry("Settings: Backup", () => (
  <Page>
    <Apart>
      <Labelled><Caption>Every hour: the page says the last and the next</Caption>
        <Settings structure="rooms" initialPlace={{ area: "storage", thing: "backup" }} width={W} height={H} testID="settings-backup" />
      </Labelled>
      <Labelled><Caption>Manually: there is no next one</Caption>
        <Settings structure="rooms" initialPlace={{ area: "storage", thing: "backup" }} initialValues={{ "backup.often": "Manually" }} width={W} height={H} testID="settings-backup-manual" />
      </Labelled>
    </Apart>
    <Note $width="apart">{`How often is chosen under Where: every hour, every day, every week or manually. ${FAKE}`}</Note>
  </Page>
), { group: GROUP, size: [1904, 840], padding: 24, background: "sunken" });

// The Screen page, which follows what is connected (owner, 2026-12-29: "a mix of A and C").
const THREE: readonly Fake[] = [fake(useConnectedScreens, () => THREE_SCREENS)];
export const Screen = entry("Settings: Screen", () => (
  <Page>
    <Apart>
      <Labelled><Caption>Several screens: drag them, or go into one</Caption>
        <Fakes fakes={THREE}><Settings structure="rooms" initialPlace={{ area: "screen" }} width={W} height={TALL} testID="settings-screen" /></Fakes>
      </Labelled>
      <Labelled><Caption>One screen: its settings right here</Caption>
        <Settings structure="rooms" initialPlace={{ area: "screen" }} width={W} height={TALL} testID="settings-screen-one" />
      </Labelled>
    </Apart>
    <Note $width="apart">{`The menu bar is on every screen, so there is no row for it. The dock is on the main one. The size pictures are the corner of a window with a few words. The arrangement shows the wallpaper chosen in Appearance. ${FAKE}`}</Note>
  </Page>
), { group: GROUP, size: [1904, 1040], padding: 24, background: "sunken" });
export const ScreensInside = entry("Settings: Screen, gone into one of several", () => (
  <Page>
    <Apart>
      <Labelled><Caption>The 27-inch monitor</Caption>
        <Fakes fakes={THREE}><Settings structure="rooms" initialPlace={{ area: "screen", screen: "desk" }} width={W} height={H} testID="settings-screen-desk" /></Fakes>
      </Labelled>
      <Labelled><Caption>The 24-inch monitor, turned upright</Caption>
        <Fakes fakes={THREE}><Settings structure="rooms" initialPlace={{ area: "screen", screen: "side" }} width={W} height={H} testID="settings-screen-side" /></Fakes>
      </Labelled>
    </Apart>
    <Note $width="apart">{`Back returns to the list. ${FAKE}`}</Note>
  </Page>
), { group: GROUP, size: [1904, 840], padding: 24, background: "sunken" });

export const Smallest = entry("Settings: at its smallest", () => (
  <Page>
    <Grid>
      {([["you", "people"], ["network", "network"], ["language", undefined], ["agents", undefined], ["updates", undefined], ["look", "wallpaper"]] as const).map(([area, thing]) => (
        <Settings key={`${area}-${thing}`} structure="rooms" initialPlace={{ area, thing }} width={720} height={480} testID={`settings-small-${area}-${thing}`} />
      ))}
      <Settings structure="rooms" initialQuery="scroll" width={720} height={480} testID="settings-small-search" />
      <Settings structure="rooms" initialPlace={{ area: "screen" }} width={720} height={480} testID="settings-small-screen-one" />
      <Fakes fakes={THREE}>
        <Settings structure="rooms" initialPlace={{ area: "screen" }} width={720} height={480} testID="settings-small-screen" />
        <Settings structure="rooms" initialPlace={{ area: "screen", screen: "side" }} width={720} height={480} testID="settings-small-screen-side" />
      </Fakes>
    </Grid>
  </Page>
), { group: GROUP, size: [1856, 3200], padding: 24, background: "sunken" });

// What is behind each area's other tabs, to be seen without pressing.
const OTHER_TABS: readonly { readonly area: string; readonly thing: ThingId; readonly caption: string }[] = [
  { area: "devices", thing: "printers", caption: "Devices: Printers" },
  { area: "look", thing: "desktop", caption: "Appearance: Dock & Windows" },
  { area: "agents", thing: "agentAccess", caption: "Agents: Access" },
  { area: "input", thing: "trackpad", caption: "Keyboard & Mouse: Trackpad" },
  { area: "input", thing: "mouse", caption: "Keyboard & Mouse: Mouse" },
  { area: "apps", thing: "appDefaults", caption: "Apps: Defaults" },
  { area: "battery", thing: "batteryHealth", caption: "Battery: Health" },
  { area: "battery", thing: "sleep", caption: "Battery: Sleep" },
  { area: "storage", thing: "backup", caption: "Storage: Backup, here with one that did not finish" },
  { area: "updates", thing: "about", caption: "Maintenance: System" },
  { area: "language", thing: "time", caption: "Language & Time: Time" },
];

export const OtherTabs = entry("Settings: the other tabs", () => (
  <Page>
    <Grid>
      {OTHER_TABS.map(({ area, thing, caption }) => (
        <Labelled key={thing}><Caption>{caption}</Caption>
          <Fakes fakes={NEEDS_A_LOOK}><Settings structure="rooms" initialPlace={{ area, thing }} width={880} height={600} testID={`settings-tab-${thing}`} /></Fakes>
        </Labelled>
      ))}
    </Grid>
    <Note $width="apart">{`Account, Network, Wallpaper, Screen and search have their own entries. ${FAKE}`}</Note>
  </Page>
), { group: GROUP, size: [1856, 4760], padding: 24, background: "sunken" });

// The battery's room in every organization, and its states.
const NOTHING_RECORDED = fake(useSystem, () => ({ ...COMPUTER, batteryRecord: undefined, batteryLastFull: undefined, batteryLastSleep: undefined, batteryWattHours: undefined }));
const DESKTOP: readonly Fake[] = [fake(useBatteryStatus, () => ({ status: "noBattery" })), NOTHING_RECORDED];

export const BatteryEverywhere = entry("Settings: battery in each organization", () => (
  <Page>
    <Apart>
      <Labelled><Caption>One subject an area: Battery</Caption><Settings structure="rooms" initialPlace={{ area: "battery" }} width={W} height={H} testID="settings-battery-rooms" /></Labelled>
      <Labelled><Caption>Home first: Battery, one step in</Caption><Settings structure="home" initialPlace={{ area: "battery" }} width={W} height={H} testID="settings-battery-home" /></Labelled>
    </Apart>
    <Apart>
      <Labelled><Caption>By what you want to do: Battery & Storage</Caption><Settings structure="intents" initialPlace={{ area: "power" }} width={W} height={H} testID="settings-battery-intents" /></Labelled>
      <Labelled><Caption>As macOS does it: Battery</Caption><Settings structure="reference" initialPlace={{ area: "battery" }} width={W} height={H} testID="settings-battery-reference" /></Labelled>
    </Apart>
    <Note $width="apart">The battery's page is the same in every organization; only where it sits changes. The level is drawn every half hour, charging in a lighter green, low in amber. The screen-on minutes under it share its hours. Pressing an hour selects it in both charts, and the list of what used the battery follows. The charts are drawn with the framework's own elements: it has no chart component yet (AREAS.md says what one would need). {FAKE}</Note>
  </Page>
), { group: GROUP, size: [1904, 1560], padding: 24, background: "sunken" });

export const BatteryStates = entry("Settings: battery: an afternoon, ten days, a desktop", () => (
  <Page>
    <Apart>
      <Labelled><Caption>3 PM to 4 PM selected: what drained it this afternoon</Caption>
        <Settings structure="rooms" initialPlace={{ area: "battery" }} initialValues={{ "battery.selected": 22 }} initialMark="battery.usage" width={W} height={TALL} testID="settings-battery-hour" />
      </Labelled>
      <Labelled><Caption>The last 10 days</Caption>
        <Settings structure="rooms" initialPlace={{ area: "battery" }} initialValues={{ "battery.range": "days" }} width={W} height={TALL} testID="settings-battery-days" />
      </Labelled>
    </Apart>
    <Labelled><Caption>A desktop, with no battery: the area is Power</Caption>
      <Fakes fakes={DESKTOP}><Settings structure="rooms" initialPlace={{ area: "battery" }} width={W} height={H} testID="settings-battery-desktop" /></Fakes>
    </Labelled>
    <Note $width="apart">{`On a computer with no battery, what is about the battery is not shown, the area is named for what is left (Power), and the power mode and sleep stay. ${FAKE}`}</Note>
  </Page>
), { group: GROUP, size: [1904, 1760], padding: 24, background: "sunken" });

// What the computer cannot say (T498's battery controller, by its own states): one entry each,
// over the same screen. The rule is one: a missing figure is a missing row, never a zero and
// never an older value.
const missing = (title: string, height: number, fakes: readonly Fake[], note: string, thing?: ThingId) => entry(`Settings: ${title}`, () => (
  <Page>
    <Fakes fakes={fakes}><Settings structure="rooms" initialPlace={{ area: "battery", thing }} height={height} testID="settings-missing" /></Fakes>
    <Note $width="window">{`${note} ${FAKE}`}</Note>
  </Page>
), { group: GROUP, size: [1028, height + 160], padding: 24, background: "sunken" });

export const PowerNoBattery = entry("Settings: Power, on a computer with no battery", () => (
  <Page>
    <Fakes fakes={DESKTOP}><Settings structure="rooms" initialPlace={{ area: "battery" }} height={720} testID="settings-power" /></Fakes>
    <Note $width="window">{`The area is Power and it is one page. Kept: the power mode, the screen off and sleep. Gone: everything about the battery, and the pairs for on battery and plugged in. New here, not built and not decided: what the power button does, waking for the network, and starting again after a power cut. ${FAKE}`}</Note>
  </Page>
), { group: GROUP, size: [1028, 880], padding: 24, background: "sunken" });
export const BatteryNoHistory = missing("battery missing: no history yet", 680, [NOTHING_RECORDED],
  "The first day: the live level, and one line in the graph's place that says it fills as the computer is used. The list of what used the battery comes with the record.");
export const BatteryNoHealth = missing("battery missing: no health figure", 680, [fake(useBatteryStatus, () => ({ ...LAPTOP_BATTERY, health: undefined, chargeCycles: undefined }))],
  "A battery that does not report its health: the rows are left out, not shown as unknown. The charge limit stays.", "batteryHealth");
export const BatteryUnknown = missing("battery missing: not known yet", 680, [fake(useBatteryStatus, () => ({ status: "unknown" }))],
  "No answer yet: said in words, with no older reading. The room keeps its name, since this does not mean there is no battery.");
export const BatteryNoService = missing("battery missing: cannot be read", 680, [fake(useBatteryStatus, () => ({ status: "noService" }))],
  "The power service does not answer: one line says so, and that it comes back by itself. What is only a preference (the power mode, the percentage in the menu bar) stays.");

export const BatteryPartial = entry("Settings: battery missing: single readings", () => (
  <Page>
    <Apart>
      <Labelled><Caption>Charging with no time to full, and charge cycles with no capacity</Caption>
        <Fakes fakes={[NOTHING_RECORDED, fake(useBatteryStatus, () => ({ ...LAPTOP_BATTERY, state: "charging", timeToEmpty: undefined, health: undefined }))]}>
          <Settings structure="rooms" initialPlace={{ area: "battery" }} width={W} height={H} testID="settings-partial-charging" />
        </Fakes>
      </Labelled>
      <Labelled><Caption>A battery that does not give its level</Caption>
        <Fakes fakes={[NOTHING_RECORDED, fake(useBatteryStatus, () => ({ ...LAPTOP_BATTERY, level: undefined, timeToEmpty: undefined, chargeCycles: undefined }))]}>
          <Settings structure="rooms" initialPlace={{ area: "battery" }} width={W} height={H} testID="settings-partial-level" />
        </Fakes>
      </Labelled>
    </Apart>
    <Note $width="apart">{`Each reading of a battery may be missing by itself: the others stand. ${FAKE}`}</Note>
  </Page>
), { group: GROUP, size: [1904, 860], padding: 24, background: "sunken" });

const NOT_MEASURED: readonly Fake[] = [fake(useSystem, () => ({
  ...COMPUTER,
  storage: { diskSize: 512, account: { capacity: 320, free: 90, growth: undefined, files: 188, appData: undefined } },
}))];
export const SignInPagesMissing = entry("Settings: sign-in pages missing: cannot be read", () => (
  <Page>
    <Fakes fakes={[fake(useSystem, () => ({ ...COMPUTER, signInPages: "unreadable" }))]}><Settings structure="rooms" initialPlace={{ area: "network" }} testID="settings-sign-in-pages" /></Fakes>
    <Note $width="window">{`The saved setting cannot be read: it is not shown as Off, no check is made by itself, and either choice sets it again. ${FAKE}`}</Note>
  </Page>
), OPTIONS);

const NO_STORAGE: readonly Fake[] = [fake(useSystem, () => ({ ...COMPUTER, storage: undefined }))];

export const ScreenNoSensor = entry("Settings: screen missing: no light sensor", () => (
  <Page>
    <Fakes fakes={[fake(useSystem, () => ({ ...COMPUTER, hasLightSensor: false }))]}><Settings structure="rooms" initialPlace={{ area: "screen" }} testID="settings-screen-no-sensor" /></Fakes>
    <Note $width="window">{`A computer that cannot read the light in the room: the switch is not there, and search does not offer it. Brightness by hand stays. ${FAKE}`}</Note>
  </Page>
), OPTIONS);

export const StorageMissing = entry("Settings: storage missing: no figure", () => (
  <Page>
    <Apart>
      <Labelled><Caption>Apps' data has not been measured, nor how much the account can grow</Caption>
        <Fakes fakes={NOT_MEASURED}><Settings structure="rooms" initialPlace={{ area: "storage", thing: "storage" }} width={W} height={480} testID="settings-storage-part" /></Fakes>
      </Labelled>
      <Labelled><Caption>The storage cannot be read</Caption>
        <Fakes fakes={NO_STORAGE}><Settings structure="rooms" initialPlace={{ area: "storage", thing: "storage" }} width={W} height={480} testID="settings-storage-none" /></Fakes>
      </Labelled>
    </Apart>
    <Note $width="apart">{`A part with no figure is in Everything Else, so the bar still adds up to the account's size. With the growth not known, the headline says only what is free now. With no answer at all, the row is not there. ${FAKE}`}</Note>
  </Page>
), { group: GROUP, size: [1904, 640], padding: 24, background: "sunken" });

// "Update Apps Automatically" (T852): a service keeps its value, so a press is not yet the answer.
const APP_UPDATES = SETTINGS.filter((p) => p.setting.id === "updates.apps" || p.setting.id === "updates.appsAway").map((p) => p.setting);

const AppUpdatesAlone: FC<{ readonly isOn: boolean; readonly testID: string }> = props => {
  const { isOn, testID } = props;
  const { values, setValue } = useSettingValues({ "updates.apps": isOn });
  return (
    <Section testID={testID}>
      {APP_UPDATES.map((s) => <SettingRow key={s.id} setting={s} values={values} isMarked={false} testID={`${testID}-${s.id}`} onChange={setValue} onOpenApp={() => {}} />)}
    </Section>
  );
};

const APP_UPDATES_STATES: readonly { readonly state: AppUpdatesState; readonly isOn: boolean; readonly caption: string }[] = [
  { state: "ready", isOn: false, caption: "Off: apps are not updated while you are away either" },
  { state: "saving", isOn: true, caption: "Just turned on: the change is being saved" },
  { state: "refused", isOn: true, caption: "Turning it off was refused: the switch is back where it was" },
  { state: "checking", isOn: true, caption: "No reply came: what was saved is being checked" },
  { state: "unreadable", isOn: true, caption: "The saved setting cannot be read" },
  { state: "unavailable", isOn: true, caption: "The update service does not answer" },
];

export const AppUpdates = entry("Settings: updating apps automatically", () => (
  <Page>
    <Apart>
      <Labelled><Caption>As it usually is, in Apps</Caption>
        <Settings structure="rooms" initialPlace={{ area: "apps", thing: "appDefaults" }} width={W} height={1100} testID="settings-app-updates" />
      </Labelled>
      <States>
        {APP_UPDATES_STATES.map(({ state, isOn, caption }) => (
          <Labelled key={state}><Caption>{caption}</Caption>
            <Fakes fakes={[fake(useSystem, () => ({ ...COMPUTER, appUpdates: state }))]}><AppUpdatesAlone isOn={isOn} testID={`settings-app-updates-${state}`} /></Fakes>
          </Labelled>
        ))}
      </States>
    </Apart>
    <Note $width="apart">{`The line under the title says what is going on, in the description's place, so the row never changes height. A switch is there only when there is a position to show: when the setting cannot be read it is not shown as Off, and either choice sets it again. Updating apps while you are away is part of it: that switch waits unless the first is known to be on, and keeps showing its own choice. It is a proposal, since the update service has only the first so far. A press that is taken answers, and the rows are as usual. It is with the apps, where every reviewer looked for it. The system's own updates are the separate switch in Updates. ${FAKE}`}</Note>
  </Page>
), { group: GROUP, size: [1904, 1140], padding: 24, background: "window" });
