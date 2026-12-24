// The Settings prototype on the canvas (T372): the three candidate organizations and the
// reference, each a whole window with the test's verdict under it; search; the two ways to lay
// out a pane; the area icons; and the first screens in the leading organization. The design is
// in AREAS.md beside this file.
import { entry } from "@rouge-kit/canvas";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Icon } from "@rouge-kit/components";
import type { FC } from "react";
import { SETTINGS, THINGS, type Hue } from "./catalog.ts";
import { STRUCTURES, type StructureId } from "./structures.ts";
import { verdictOf } from "./test-list.ts";
import { LAPTOP_BATTERY, useBatteryStatus } from "./useBatteryStatus.ts";
import { COMPUTER, useSystem, type AppUpdatesState } from "./useSystem.ts";
import { useSettingValues } from "./useSettingValues.ts";
import { AreaTile } from "./areaTile.tsx";
import { FormGroup } from "./formGroup.tsx";
import { PaneLookContext } from "./paneLook.ts";
import { SettingRow } from "./settingRow.tsx";
import { Settings } from "./settings.tsx";

//
// Constants.
//

const GROUP = "Prototypes/Settings";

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

export const Rooms = entry("Settings: one subject an area", () => (
  <Candidate id="rooms" note="Leading candidate. Fourteen areas, one subject each, in five short groups; what shares an area follows three reviewers who sorted the settings without having seen ours. An area shows its settings on one page wherever they fit. Search first: type anywhere, with nothing clicked (try “dark”, “bigger text”, “mouse speed”, “rollback”), Return opens the first result with the setting marked." />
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

export const AreaLines = entry("Settings: the sidebar's second line (compare)", () => (
  <Page>
    <Apart>
      <Labelled><Caption>Names only (the lead)</Caption><Settings structure="rooms" initialPlace={{ area: "storage" }} width={880} height={780} testID="settings-names" /></Labelled>
      <Labelled><Caption>With a second line</Caption><Settings structure="rooms" initialPlace={{ area: "storage" }} hasAreaLines width={880} height={780} testID="settings-lines" /></Labelled>
    </Apart>
    <Note $width="apart">Three reviewers who had not seen the design said where they would look for 66 things, from the sidebar alone. The first look was right for 64, 64 and 65 of them with names only, and for 64, 64 and 64 with the second line; with names only they were less often sure (24, 21 and 20 times leaning or guessing, against 14, 15 and 13). With the line, the sidebar needs a window about 740 points tall; with names only, about 540.</Note>
  </Page>
), { group: GROUP, size: [1904, 920], padding: 24, background: "sunken" });

export const Search = entry("Settings: search", () => (
  <Page>
    <Apart>
      <Labelled><Caption>“bigger text”</Caption><Settings structure="rooms" initialQuery="bigger text" width={880} height={560} testID="settings-search-a" /></Labelled>
      <Labelled><Caption>“rollback”, in Home first</Caption><Settings structure="home" initialQuery="rollback" width={880} height={560} testID="settings-search-b" /></Labelled>
    </Apart>
    <Note $width="apart">Every setting is found by its name, by its other words (synonyms, other systems' names, the task in a person's words) and by its area's name; each key filters at once (a scan of about 150 settings takes well under a millisecond). A result says where the setting lives in this organization; a switch turns in the result itself; anything else opens its pane with the setting marked.</Note>
  </Page>
), { group: GROUP, size: [1904, 680], padding: 24, background: "sunken" });

export const Panes = entry("Settings: pane layout (compare)", () => (
  <Page>
    <Apart>
      <Labelled><Caption>Panels: grouped rows, descriptions under the label</Caption>
        <Settings structure="rooms" initialPlace={{ area: "updates" }} width={880} height={720} testID="settings-panels" />
      </Labelled>
      <Labelled><Caption>Form: a label column, descriptions under the control</Caption>
        <PaneLookContext.Provider value="form">
          <Settings structure="rooms" initialPlace={{ area: "updates" }} width={880} height={720} testID="settings-form" />
        </PaneLookContext.Provider>
      </Labelled>
    </Apart>
    <Note $width="apart">How a pane lays out its settings. Panels (the lead): each group on a rounded panel, a row's description under its label, the control at the end. Form: the classic form, labels in a column ending against their controls, no panels. Destructive actions (Erase, Reset, Uninstall) stand apart at a pane's end, in the danger color, and ask in a dialog with large controls.</Note>
  </Page>
), { group: GROUP, size: [1904, 860], padding: 24, background: "sunken" });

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

export const WifiNetwork = screen("Wi-Fi & Network", "network", "Every way onto a network on one page: Wi-Fi and the networks in range, the known ones, VPN and private networks, shared folders, the cable and the proxy.");
export const BluetoothPrinters = screen("Bluetooth & Printers", "devices", "What is paired with or plugged into this computer, each with its one way to add another.");
export const Screen = screen("Screen", "screen", "The display itself: its size in five steps from larger text to more space, no number to type (D208), and never the way it is drawn (the owner on T292: apps draw at the exact scale); the text's size beside it; brightness, with one switch that lets the screen and the keyboard's light follow the room (T601), absent where the light cannot be read; warmer colors at night. Turning off is one row away, with sleep.");
export const DesktopAppearance = screen("Desktop & Appearance", "look", "How it looks: light or dark, the accent, the wallpaper, then the Dock, windows and screen corners.");
export const SoundNotifications = screen("Sound & Notifications", "sound", "The volume and where sound goes first; the microphone; Do Not Disturb and each app's notifications.");
export const KeyboardMouse = screen("Keyboard & Mouse", "input", "The keyboard first, with the shortcut key (Command, Control, or by keyboard: T094) at its top; then the trackpad and the mouse, each with its own speed and scroll direction.");
export const LanguageTime = screen("Language & Time", "language", "Language, region and time zone first; formats and the clock under them.");
export const AppsAgents = screen("Apps & Agents", "apps", "Each app, what opens at sign-in or runs in the background, the default apps; then what agents can reach and their tools.");
export const PrivacySecurity = screen("Privacy & Security", "privacy", "What apps can use by kind (the same switches as an app's page: one truth, two ways in), the camera and microphone light that cannot be turned off, the encryption of your files, saved passwords, and whether the system is as it was made. The password and the screen lock live in You & Accounts, one row away.");
export const AppDetail = entry("Settings: an app's page", () => (
  <Page>
    <Settings structure="rooms" initialPlace={{ area: "apps", app: "calls" }} testID="settings-app" />
    <Note $width="window">{`Everything about one app in one place: what it can use, whether it opens at sign-in or keeps running (never unseen), its size, and the actions that remove something, apart at the end. ${FAKE}`}</Note>
  </Page>
), OPTIONS);
export const YouAccounts = screen("You & Accounts", "you", "You (name, picture, password, signing in), the online accounts that fill Mail, Calendar and Contacts, sync, and the other people on this computer.");
export const UpdatesAbout = screen("Updates & About", "updates", "The system: its update, going back to the previous version (D185), the channel, apps' updates; then this computer's version and name, and starting over, one row away. Here with an update ready.", NEEDS_A_LOOK);
export const StorageBackup = screen("Storage & Backup", "storage", "Your files and where they are kept: the space left, then the backup, as simple as Time Machine, with file history on this disk said plainly not to be a backup. Here with a backup that did not finish.", NEEDS_A_LOOK);
export const BatteryPower = screen("Battery & Power", "battery", "The battery: its level over the last 24 hours or 10 days (press an hour or a day), the screen-on time, what the last sleep used, what used it, its health where the battery reports it, a charge limit where the hardware supports it; then turning the screen off and sleep, together.");

// The battery's room in every organization, and its states.
const NOTHING_RECORDED = fake(useSystem, () => ({ ...COMPUTER, batteryRecord: undefined, batteryLastFull: undefined, batteryLastSleep: undefined, batteryWattHours: undefined }));
const DESKTOP: readonly Fake[] = [fake(useBatteryStatus, () => ({ status: "noBattery" })), NOTHING_RECORDED];
const W = 880;
const H = 700;
const TALL = 1320;

export const BatteryEverywhere = entry("Settings: battery in each organization", () => (
  <Page>
    <Apart>
      <Labelled><Caption>One subject an area: Battery & Power</Caption><Settings structure="rooms" initialPlace={{ area: "battery" }} width={W} height={H} testID="settings-battery-rooms" /></Labelled>
      <Labelled><Caption>Home first: Battery & Power, one step in</Caption><Settings structure="home" initialPlace={{ area: "battery" }} width={W} height={H} testID="settings-battery-home" /></Labelled>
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
    <Labelled><Caption>A desktop, with no battery: the area is Power & Sleep</Caption>
      <Fakes fakes={DESKTOP}><Settings structure="rooms" initialPlace={{ area: "battery" }} width={W} height={H} testID="settings-battery-desktop" /></Fakes>
    </Labelled>
    <Note $width="apart">{`On a computer with no battery, what is about the battery is not shown, the area is named for what is left (Power & Sleep), and the power mode and sleep stay. ${FAKE}`}</Note>
  </Page>
), { group: GROUP, size: [1904, 2180], padding: 24, background: "sunken" });

// What the computer cannot say (T498's battery controller, by its own states): one entry each,
// over the same screen. The rule is one: a missing figure is a missing row, never a zero and
// never an older value.
const missing = (title: string, height: number, fakes: readonly Fake[], note: string) => entry(`Settings: ${title}`, () => (
  <Page>
    <Fakes fakes={fakes}><Settings structure="rooms" initialPlace={{ area: "battery" }} height={height} testID="settings-missing" /></Fakes>
    <Note $width="window">{`${note} ${FAKE}`}</Note>
  </Page>
), { group: GROUP, size: [1028, height + 160], padding: 24, background: "sunken" });

export const BatteryNone = missing("battery missing: no battery", 680, DESKTOP,
  "A computer with no battery: nothing about the battery is there, not even an empty graph. The area is Power & Sleep, with the power mode and sleep.");
export const BatteryNoHistory = missing("battery missing: no history yet", 760, [NOTHING_RECORDED],
  "The first day: the live level is shown, and one line in the graph's place says it fills as the computer is used. The list of what used the battery comes with the record, and the last full charge once there has been one.");
export const BatteryNoHealth = missing("battery missing: no health figure", 1340, [fake(useBatteryStatus, () => ({ ...LAPTOP_BATTERY, health: undefined, chargeCycles: undefined }))],
  "A battery that does not report its health: the rows are left out, not shown as unknown. The charge limit stays.");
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
    <FormGroup title={undefined} footnote={undefined} testID={testID}>
      {APP_UPDATES.map((s, i) => <SettingRow key={s.id} setting={s} values={values} isFirst={i === 0} isMarked={false} testID={`${testID}-${s.id}`} onChange={setValue} onOpenApp={() => {}} />)}
    </FormGroup>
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
      <Labelled><Caption>As it usually is, on the Updates page</Caption>
        <Settings structure="rooms" initialPlace={{ area: "updates", thing: "updates" }} width={W} height={H} testID="settings-app-updates" />
      </Labelled>
      <States>
        {APP_UPDATES_STATES.map(({ state, isOn, caption }) => (
          <Labelled key={state}><Caption>{caption}</Caption>
            <Fakes fakes={[fake(useSystem, () => ({ ...COMPUTER, appUpdates: state }))]}><AppUpdatesAlone isOn={isOn} testID={`settings-app-updates-${state}`} /></Fakes>
          </Labelled>
        ))}
      </States>
    </Apart>
    <Note $width="apart">{`The line under the title says what is going on, in the description's place, so the row never changes height. A switch is there only when there is a position to show: when the setting cannot be read it is not shown as Off, and either choice sets it again. Updating apps while you are away is part of it: that switch waits unless the first is known to be on, and keeps showing its own choice; it is a proposal, since the update service has only the first so far. A press that is taken answers, and the rows are as usual. The system's own updates are the separate switch at the top of the page. ${FAKE}`}</Note>
  </Page>
), { group: GROUP, size: [1904, 1140], padding: 24, background: "window" });
