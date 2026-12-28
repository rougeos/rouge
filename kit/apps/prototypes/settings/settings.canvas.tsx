// The Settings prototype on the canvas (T372): the first screens in the leading organization; what is
// still to be chosen, side by side (the Screen page, the names, the links, where typing is); the
// candidate organizations and the reference, each with the test's verdict; search; the area icons. The
// design is in AREAS.md beside this file.
import { entry } from "@rouge-kit/canvas";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Icon, Section } from "@rouge-kit/components";
import type { FC } from "react";
import { SETTINGS, THINGS, type Hue, type ThingId } from "./catalog.ts";
import { roomsWith, STRUCTURES, type PageLayout, type StructureId, type SystemName } from "./structures.ts";
import { verdictOf } from "./test-list.ts";
import { LAPTOP_BATTERY, useBatteryStatus } from "./useBatteryStatus.ts";
import { THREE_SCREENS, TWO_SCREENS, useConnectedScreens } from "./useScreens.ts";
import { COMPUTER, useSystem, type AppUpdatesState } from "./useSystem.ts";
import { useSettingValues } from "./useSettingValues.ts";
import { AreaTile } from "./areaTile.tsx";
import type { ScreenLook } from "./screen-view.ts";
import { SettingRow } from "./settingRow.tsx";
import { Settings } from "./settings.tsx";

//
// Constants.
//

const GROUP = "Prototypes/Settings";

// Two windows side by side: their width, their height, and a tall page's.
const W = 880, H = 700, TALL = 900;

const FAKE = "What is fake: every value starts from a made-up laptop and lives in memory; rows that go to a page not drawn yet (a network's details, keyboard shortcuts, learned words) do nothing; nothing is applied to the system.";

const CAVEAT = "The look-words and the areas were written by the same agent, so a low count here is partly by construction: it needs a hallway test with people. The reference's steps are understated (our panes are flatter than its tabs and sheets).";

const verdictText = (id: StructureId) => {
  const v = verdictOf(STRUCTURES[id]);
  return `The test (AREAS.md): ${v.count} things people open Settings for, without search. Steps in all ${v.steps} (mean ${(v.steps / v.count).toFixed(2)}); within one step ${v.withinOne}; wrong first look ${v.wrong}; no obvious place ${v.none}. ${CAVEAT}`;
};

// An update ready to restart, and a backup that did not finish.
const NEEDS_A_LOOK: readonly Fake[] = [
  fake(useSystem, () => ({
    ...COMPUTER,
    update: { ...COMPUTER.update, state: "ready", newVersion: "1.5" },
    backup: { ...COMPUTER.backup, state: "failed", reason: "Backup Drive was not connected. The next backup starts when it is." },
  })),
];

//
// Style.
//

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
      apart: "w-[1856px]",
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
  return `Of the ${v.count} things people open Settings for, ${v.withinOne} are one press away; ${v.steps} presses for all of them.`;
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
    <Note $width="apart">{`Each window is live: open Network, Battery, Agents or Your Account in each, and search in any of them. ${FAKE}`}</Note>
  </Page>
), { group: GROUP, size: [1856, 1340], padding: 24, background: "sunken" });

export const Rooms = entry("Settings: one subject an area", () => (
  <Candidate id="rooms" note="Leading candidate. Your own account first, then seventeen areas, one subject each, named with one word wherever one says it all. An area of several parts has a tab for each. Search first: type anywhere, with nothing clicked (try “dark”, “bigger text”, “mouse speed”, “rollback”), Return opens the first result with the setting marked." />
), OPTIONS);

export const Home = entry("Settings: home first", () => (
  <Candidate id="home" note="Home and search are one surface: the page opens on what is used every day, live, and what needs a look; typing anywhere turns it into results. The same areas below, as tiles to go into, with Back." />
), OPTIONS);

export const Intents = entry("Settings: by what you want to do", () => (
  <Candidate id="intents" note="Areas named by the goal (Connect, See & Hear, Type & Point, Keep Safe) rather than by the thing. Each row says what is inside it." />
), OPTIONS);

export const Reference = entry("Settings: as macOS does it (reference)", () => (
  <Candidate id="reference" note="The reference to beat, not a candidate: macOS's own organization (its pane names, General's sub-pages) filled with our settings, so the test compares organizations, not contents." />
), OPTIONS);

export const Search = entry("Settings: search", () => (
  <Page>
    <Apart>
      <Labelled><Caption>“bigger text”</Caption><Settings structure="rooms" initialQuery="bigger text" width={880} height={560} testID="settings-search-a" /></Labelled>
      <Labelled><Caption>“rollback”, in Home first</Caption><Settings structure="home" initialQuery="rollback" width={880} height={560} testID="settings-search-b" /></Labelled>
    </Apart>
    <Note $width="apart">Every setting is found by its name, by its other words (synonyms, other systems' names, the task in a person's words) and by its area's name; each key filters at once (a scan of about 150 settings takes well under a millisecond). A result says where the setting lives in this organization; a switch turns in the result itself; anything else opens its pane with the setting marked.</Note>
  </Page>
), { group: GROUP, size: [1904, 680], padding: 24, background: "sunken" });

export const Icons = entry("Settings: area icons (compare)", () => (
  <Page>
    <IconRows>
      <IconRow><RowLabel>A. White solid glyph on a colored tile (the lead)</RowLabel>{THINGS.map((t) => <AreaTile key={t.id} icon={t.icon} hue={t.hue} size="medium" />)}</IconRow>
      <IconRow><RowLabel>A, at sidebar size</RowLabel>{THINGS.map((t) => <AreaTile key={t.id} icon={t.icon} hue={t.hue} size="small" />)}</IconRow>
      <IconRow><RowLabel>A, at page size</RowLabel>{THINGS.slice(0, 13).map((t) => <AreaTile key={t.id} icon={t.icon} hue={t.hue} size="large" />)}</IconRow>
      <IconRow><RowLabel>B. Line glyph in the text color, no tile</RowLabel>{THINGS.map((t) => <Plain key={t.id} role="none"><Icon icon={t.icon} size={18} /></Plain>)}</IconRow>
      <IconRow><RowLabel>C. Line glyph in the area's color, no tile</RowLabel>{THINGS.map((t) => <Colored key={t.id} role="none" $hue={t.hue as Hue}><Icon icon={t.icon} size={18} /></Colored>)}</IconRow>
    </IconRows>
    <Note $width="icons">Areas' icons. A: the app icons' chosen direction made small: a white solid glyph on a tile of the area's color, lit from above, the app icons' palette. Solid glyphs: Wi-Fi is the icon every app shares; thirteen drawn for this by an outside drawing agent (Bluetooth, display, keyboard, trackpad, hand, drive, accessibility, backup, update, appearance, accounts, printer, power), the rest the icon set's own filled twins; where neither exists the line glyph is used (VPN, Dock). B and C: the icon set's line glyphs, as GNOME and Windows draw theirs.</Note>
  </Page>
), { group: GROUP, size: [960, 420], padding: 24, background: "window" });

// The first screens, in the leading organization.
const screen = (title: string, area: string, note: string, fakes?: readonly Fake[]) => entry(`Settings: ${title}`, () => (
  <Page>
    {fakes ? <Fakes fakes={fakes}><Settings structure="rooms" initialPlace={{ area }} testID={`settings-${area}`} /></Fakes> : <Settings structure="rooms" initialPlace={{ area }} testID={`settings-${area}`} />}
    <Note $width="window">{`${note} ${FAKE}`}</Note>
  </Page>
), OPTIONS);

export const YourAccount = screen("Your Account", "you", "You: your name and picture, your password, how you sign in; sync is shown as coming, with nothing to press. The internet accounts that fill Mail, Calendar and Contacts are on their own tab.");
export const OtherUsers = screen("Other Users", "people", "The other people who use this computer: adding one, then everyone.");
export const Network = screen("Network", "network", "Wi-Fi first: the switch, the known networks, and whether the computer checks for sign-in pages (T2159: on at the start; the sentence says what it asks, and what is left when it is off). The networks in range are last, because the list has no end.");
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
    <Note $width="apart">{`Five collections, each a row that scrolls sideways; a press sets the picture at once. With a picture of its own for the lock screen, press Desktop or Lock Screen above to say which one the collections set. The pictures are drawn stand-ins: photos take their place as soon as files are in the folder the page reads. ${FAKE}`}</Note>
  </Page>
), { group: GROUP, size: [1904, 1040], padding: 24, background: "sunken" });
export const Sound = screen("Sound", "sound", "Where sound goes and how loud, then the same two for the microphone, in the same order; then the alerts. Each section has its title.");
export const Notifications = screen("Notifications", "notifications", "Do Not Disturb, what every app follows, then each app: the list without an end is last.");
export const KeyboardMouse = screen("Keyboard & Mouse", "input", "The keys themselves first; the languages one types in and the help while typing are on Typing; the trackpad and the mouse each have a tab. Command or Control is not asked: it follows the keyboard.");
export const LanguageTime = screen("Language & Time", "language", "The language of the system and its formats; the time zone and the clock have their own tab.");
export const Apps = screen("Apps", "apps", "The installed apps first, alone on their tab; the default apps, updating apps by themselves and what opens at sign-in are on Defaults.");
export const Agents = screen("Agents", "agents", "The accounts agents work under, as the internet accounts are managed: adding one, which one a new agent uses, what happens as one nears its limit, then each account with what is used of it. What the provider does not say is said to be not known.");
export const AgentAccess = entry("Settings: Agents, Access and Work", () => (
  <Page>
    <Apart>
      <Labelled><Caption>Access: what they can reach</Caption><Settings structure="rooms" initialPlace={{ area: "agents", thing: "agentAccess" }} width={W} height={H} testID="settings-agents-access" /></Labelled>
      <Labelled><Caption>Work: how much, and how to stop them</Caption><Settings structure="rooms" initialPlace={{ area: "agents", thing: "agentWork" }} width={W} height={H} testID="settings-agents-work" /></Labelled>
    </Apart>
    <Note $width="apart">{`Access: your files, the internet, sending code out, then what is always so whatever is chosen (asked each time, or never), then each of your apps an agent asked for. Work: how many at a time, what they may spend, on battery and asleep; what is kept of what they did; and the one key that stops them all. ${FAKE}`}</Note>
  </Page>
), { group: GROUP, size: [1904, 840], padding: 24, background: "sunken" });
export const Privacy = screen("Privacy", "privacy", "What apps can use by kind (the same switches as an app's page: one truth, two ways in), the camera and microphone light that cannot be turned off, the encryption of your files, saved passwords, and whether the system is as it was made.");
export const AppDetail = entry("Settings: an app's page", () => (
  <Page>
    <Settings structure="rooms" initialPlace={{ area: "apps", app: "calls" }} testID="settings-app" />
    <Note $width="window">{`Everything about one app in one place: what it can use, whether it opens at sign-in or keeps running (never unseen), its size, and the actions that remove something, apart at the end. ${FAKE}`}</Note>
  </Page>
), OPTIONS);
export const Updates = screen("Updates", "updates", "The system's update, going back to the previous version (D185) and the channel. Here with an update ready.", NEEDS_A_LOOK);
export const About = screen("About This Computer", "about", "This computer, its version and its name; starting over has its own tab, with an icon for each way.");
export const Storage = screen("Storage", "storage", "Your files and where they are kept: the space left; and on its own tab the backup, as simple as Time Machine, with file history on this disk said plainly not to be a backup.", NEEDS_A_LOOK);
export const Battery = screen("Battery", "battery", "How it stands now, the power mode, its level over the last 24 hours or 10 days with the time the screen was on, what the last sleep used, and the apps that used it at the end. Health and sleep each have a tab.");
export const Accessibility = screen("Accessibility", "accessibility", "By what a person needs: seeing, hearing, moving.");

// The Screen page in three ways (owner, 2026-12-28: "Give me multiple options."), each with one screen
// and with three.
const THREE: readonly Fake[] = [fake(useConnectedScreens, () => THREE_SCREENS)];
const TWO: readonly Fake[] = [fake(useConnectedScreens, () => TWO_SCREENS)];
const screenOption = (title: string, look: ScreenLook, several: string, place: { readonly screen?: string }, note: string) => entry(`Settings: ${title}`, () => (
  <Page>
    <Apart>
      <Labelled><Caption>{several}</Caption>
        <Fakes fakes={THREE}><Settings structure="rooms" screenLook={look} initialPlace={{ area: "screen", ...place }} width={W} height={TALL} testID={`settings-screen-${look}`} /></Fakes>
      </Labelled>
      <Labelled><Caption>One screen</Caption>
        <Settings structure="rooms" screenLook={look} initialPlace={{ area: "screen" }} width={W} height={TALL} testID={`settings-screen-${look}-one`} />
      </Labelled>
    </Apart>
    <Note $width="apart">{`${note} ${FAKE}`}</Note>
  </Page>
), { group: GROUP, size: [1904, 1040], padding: 24, background: "sunken" });

export const ScreenA = screenOption("Screen A, one page", "page", "Three screens: drag them", {}, "The screens stand at the top, to scale: drag one, and an outline shows where it lands, always touching another and lined up with it when near. The one pressed is ringed and its settings are under it. The size is five pictures of that screen: the same window, larger or smaller on it.");
export const ScreenB = screenOption("Screen B, a tab for each screen", "tabs", "Three screens: the first tab arranges them", {}, "All Screens has the arrangement and what they share; each screen has a tab of its own. The size is one large picture of the screen, with a slider that has a stop for each size: the picture follows the knob.");
export const ScreenC = screenOption("Screen C, a list of screens", "list", "Three screens: press one to go in, or Arrange…", {}, "The screens are a list, each with how it stands now; a press goes into one, and Back returns. Arranging opens a dialog. The size is words, over a piece of a window at its real size: what is read there is as large as it will be.");
export const ScreensInside = entry("Settings: Screen B and C, one of three screens", () => (
  <Page>
    <Apart>
      <Labelled><Caption>B: the 27-inch monitor's tab</Caption>
        <Fakes fakes={THREE}><Settings structure="rooms" screenLook="tabs" initialPlace={{ area: "screen", screen: "desk" }} width={W} height={TALL} testID="settings-screen-tabs-desk" /></Fakes>
      </Labelled>
      <Labelled><Caption>C: gone into the 27-inch monitor</Caption>
        <Fakes fakes={THREE}><Settings structure="rooms" screenLook="list" initialPlace={{ area: "screen", screen: "desk" }} width={W} height={TALL} testID="settings-screen-list-desk" /></Fakes>
      </Labelled>
    </Apart>
    <Note $width="apart">{`Where a screen stands can also be said in words (Position), for those who do not drag. ${FAKE}`}</Note>
  </Page>
), { group: GROUP, size: [1904, 1040], padding: 24, background: "sunken" });
export const ScreenTwo = entry("Settings: Screen A with two screens", () => (
  <Page>
    <Fakes fakes={TWO}><Settings structure="rooms" initialPlace={{ area: "screen", screen: "desk" }} height={TALL} testID="settings-screen-two" /></Fakes>
    <Note $width="window">{`A laptop and a monitor, the monitor being set. ${FAKE}`}</Note>
  </Page>
), { group: GROUP, size: [1028, 1040], padding: 24, background: "sunken" });

// The names for what was System & Updates (owner, 2026-12-28: "Should we call it maintenance or
// something? Give me options.").
const NAMES: readonly { readonly name: SystemName; readonly area: string; readonly caption: string; readonly note: string }[] = [
  { name: "two", area: "updates", caption: "1. Two areas: Updates, and About This Computer (the lead)", note: "Each opens on what its name says. One more row in the sidebar. Starting over is a tab of About This Computer." },
  { name: "computer", area: "updates", caption: "2. This Computer", note: "Opens on the computer: its name, model and version. Updates is the second tab, so the word people look for is not in the sidebar." },
  { name: "maintenance", area: "updates", caption: "3. Maintenance", note: "Opens on Updates, then Start Over, then About. Someone who wants the version or the computer's name has no reason to look here." },
  { name: "system", area: "updates", caption: "4. System", note: "Opens on About, then Updates. Short, but everything in Settings is the system's." },
];
export const SystemNames = entry("Settings: names for System & Updates (compare)", () => (
  <Page>
    <Grid>
      {NAMES.map(({ name, area, caption, note }) => {
        const v = verdictOf(roomsWith(name, "keyboard"));
        return (
          <Labelled key={name}><Caption>{caption}</Caption>
            <Settings structure={roomsWith(name, "keyboard")} initialPlace={{ area }} width={W} height={H} testID={`settings-name-${name}`} />
            <Note $width="half">{`${note} Of ${v.count} things people look for: ${v.wrong} looked for in a wrong area first, ${v.none} with no area that names them.`}</Note>
          </Labelled>
        );
      })}
    </Grid>
  </Page>
), { group: GROUP, size: [1856, 1620], padding: 24, background: "sunken" });

// A shortcut to another area, or none (owner, 2026-12-28: "this gives multiple entry points to the same
// thing. Or maybe we should make it more clear that these are shortcuts to another section, and keep
// the name consistent with what we call that other section.").
export const Shortcuts = entry("Settings: no shortcuts, or a marked link (compare)", () => (
  <Page>
    <Apart>
      <Labelled><Caption>A. None: each setting is in one place, and search finds it (the lead)</Caption>
        <Settings structure="rooms" initialPlace={{ area: "accessibility" }} width={W} height={600} testID="settings-no-links" />
      </Labelled>
      <Labelled><Caption>B. A link under its own title, with the other area's icon and exact name</Caption>
        <Settings structure="rooms" hasElsewhere initialPlace={{ area: "accessibility" }} width={W} height={600} testID="settings-links" />
      </Labelled>
    </Apart>
    <Note $width="apart">{`In B a press goes to the other area, and the sidebar shows it. Screen has one too, to Battery, for when the screen turns off. Every other page here is A. ${FAKE}`}</Note>
  </Page>
), { group: GROUP, size: [1904, 740], padding: 24, background: "sunken" });

// The languages one types in, apart from the system's language or with it (owner, 2026-12-28: "Many
// systems have that tension. Do you have other ideas or is this something we should just accept?").
export const TypingPlaces = entry("Settings: the languages you type in (compare)", () => (
  <Page>
    <Apart>
      <Labelled><Caption>A. With the keyboard: Keyboard & Mouse, Typing (the lead)</Caption>
        <Settings structure="rooms" initialPlace={{ area: "input", thing: "typing" }} width={W} height={600} testID="settings-typing-keyboard" />
      </Labelled>
      <Labelled><Caption>A, the bridge: a new system language offers its keyboard at once</Caption>
        <Settings structure="rooms" initialPlace={{ area: "language" }} initialValues={{ "lang.primary": "Deutsch" }} width={W} height={600} testID="settings-typing-bridge" />
      </Labelled>
    </Apart>
    <Labelled><Caption>B. With the language: the same tab, in Language & Time</Caption>
      <Settings structure={roomsWith("two", "language")} initialPlace={{ area: "language", thing: "typing" }} width={W} height={600} testID="settings-typing-language" />
    </Labelled>
    <Note $width="apart">{`Choose Deutsch, Italiano or another language in the second window: a row offers to add its keyboard, and one press does it. ${FAKE}`}</Note>
  </Page>
), { group: GROUP, size: [1904, 1400], padding: 24, background: "sunken" });

export const Smallest = entry("Settings: at its smallest", () => (
  <Page>
    <Grid>
      {([["look", undefined], ["look", "wallpaper"], ["battery", undefined], ["agents", undefined]] as const).map(([area, thing]) => (
        <Settings key={`${area}-${thing}`} structure="rooms" initialPlace={{ area, thing }} width={720} height={480} testID={`settings-small-${area}-${thing}`} />
      ))}
      <Fakes fakes={THREE}>{(["page", "tabs", "list"] as const).map((look) => <Settings key={look} structure="rooms" screenLook={look} initialPlace={{ area: "screen" }} width={720} height={480} testID={`settings-small-screen-${look}`} />)}</Fakes>
    </Grid>
  </Page>
), { group: GROUP, size: [1856, 2100], padding: 24, background: "sunken" });

// What is behind each area's other tabs, to be seen without pressing.
const OTHER_TABS: readonly { readonly area: string; readonly thing: ThingId; readonly caption: string }[] = [
  { area: "you", thing: "accounts", caption: "Your Account: Internet Accounts" },
  { area: "network", thing: "network", caption: "Network: Other Connections" },
  { area: "devices", thing: "printers", caption: "Devices: Printers" },
  { area: "look", thing: "desktop", caption: "Appearance: Dock & Windows" },
  { area: "input", thing: "typing", caption: "Keyboard & Mouse: Typing" },
  { area: "input", thing: "trackpad", caption: "Keyboard & Mouse: Trackpad" },
  { area: "input", thing: "mouse", caption: "Keyboard & Mouse: Mouse" },
  { area: "apps", thing: "appDefaults", caption: "Apps: Defaults" },
  { area: "battery", thing: "batteryHealth", caption: "Battery: Health" },
  { area: "battery", thing: "sleep", caption: "Battery: Sleep" },
  { area: "storage", thing: "backup", caption: "Storage: Backup, here with one that did not finish" },
  { area: "about", thing: "reset", caption: "About This Computer: Start Over" },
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
    <Note $width="apart">{`Wallpaper, Agents and Screen have their own entries. ${FAKE}`}</Note>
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
    <Note $width="apart">The battery's page is the same in every organization; only where it sits changes. The level is drawn every half hour, charging in a lighter green, low in amber; the screen-on minutes under it share its hours. Pressing an hour selects it in both charts, and the list of what used the battery follows. The charts are drawn with the framework's own elements: it has no chart component yet (AREAS.md says what one would need). {FAKE}</Note>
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

export const BatteryNone = missing("battery missing: no battery", 680, DESKTOP,
  "A computer with no battery: nothing about the battery is there, not even an empty graph. The area is Power, with the power mode and sleep.");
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
      <Labelled><Caption>Charging, no time to full; charge cycles, no capacity</Caption>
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
    <Note $width="window">{`The saved setting cannot be read (T2159): it is not shown as Off, no check is made by itself, and either choice sets it again. ${FAKE}`}</Note>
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
    <Note $width="apart">{`The line under the title says what is going on, in the description's place, so the row never changes height. A switch is there only when there is a position to show: when the setting cannot be read it is not shown as Off, and either choice sets it again. Updating apps while you are away is part of it: that switch waits unless the first is known to be on, and keeps showing its own choice; it is a proposal, since the update service has only the first so far. A press that is taken answers, and the rows are as usual. It is with the apps, where every reviewer looked for it; the system's own updates are the separate switch in Updates. ${FAKE}`}</Note>
  </Page>
), { group: GROUP, size: [1904, 1140], padding: 24, background: "window" });
