// The design round of T2360: how a menu shows that a row among several is on. One entry a way, each
// with the real Bluetooth and Keep Awake menus with none, one and several rows on, beside Wi-Fi's
// menu, where one row can be on and the check stays. Made-up devices and apps.
import type { FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Button, Menu, MenuMarkContext, Preview, type MenuEntry, type MenuMark } from "@rouge-kit/components";
import { bluetoothFixture, fixtureDevice } from "@rouge-kit/shell-controls/bluetoothFixture";
import { bluetoothEntries } from "@rouge-kit/shell-controls/bluetoothMenu";
import { keepAwakeEntries } from "@rouge-kit/shell-controls/keepAwakeMenu";
import type { KeepAwakeApp } from "@rouge-kit/shell-controls/useKeepAwake";
import { wifiEntries } from "@rouge-kit/shell-controls/wifiMenu";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const bluetoothWith = (on: number) => bluetoothEntries(bluetoothFixture([
  fixtureDevice("Aria Headphones", "headphones", { link: on > 0 ? "connected" : "notConnected", battery: on > 0 ? 70 : undefined }),
  fixtureDevice("Slate Keys", "keyboard", { link: on > 1 ? "connected" : "notConnected" }),
  fixtureDevice("The Big Speaker in the Upstairs Studio", "speaker", { link: on > 2 ? "connected" : "notConnected" }),
  fixtureDevice("Field Mouse", "mouse"),
]));

const app = (id: string, name: string, isStopped: boolean): KeepAwakeApp => ({ id, name, isStopped });

const awakeWith = (on: number) => keepAwakeEntries([
  app("player", "Video Player", on < 1),
  app("backup", "Backup", on < 2),
  app("long", "Very Long Name Photo Library Importer", on < 3),
], undefined);

const WIFI = wifiEntries({
  shown: { kind: "joined", name: "Home", bars: 3, internet: "usual" }, isOn: true, isBusy: false, failure: undefined,
  rows: ["Home", "Studio", "Corner Cafe"].map((name, i) => ({
    key: name, name: { text: name, bytes: "" }, security: "open", bars: 3 as const, savedId: undefined, hasWrongPassword: false, isJoined: i === 0, isGone: false,
  })),
  setOn: () => undefined, join: () => undefined,
});

//
// Props.
//

interface CaseProps {
  readonly title: string;
  readonly entries: MenuEntry[];
  /** The row drawn as under the pointer. */
  readonly lit?: string;
}

interface PageProps {
  readonly mark: MenuMark | undefined;
}

//
// Style.
//

const Grid = tiwi.view`
  flex
  flex-row
  flex-wrap
  items-start
  w-[1640px]
`;

const Cell = tiwi.view`
  flex
  flex-col
  items-start
  w-[410px]
  h-[240px]
`;

//
// Component.
//

const Case: FC<CaseProps & PageProps> = props => {
  const { title, entries, lit, mark } = props;
  return (
    <Cell role="none">
      <MenuMarkContext.Provider value={{ mark, lit }}>
        <Menu label={title} entries={entries} isInitiallyOpen trigger={<Button>{title}</Button>} onAction={() => undefined} />
      </MenuMarkContext.Provider>
    </Cell>
  );
};

const Page: FC<PageProps> = props => {
  const { mark } = props;
  return (
    <Preview>
      <Grid role="none">
        <Case mark={mark} title="Bluetooth, none on" entries={bluetoothWith(0)} />
        <Case mark={mark} title="Bluetooth, one on" entries={bluetoothWith(1)} lit="device:1" />
        <Case mark={mark} title="Bluetooth, three on" entries={bluetoothWith(3)} lit="device:1" />
        <Case mark={mark} title="Keep Awake, none on" entries={awakeWith(0)} />
        <Case mark={mark} title="Keep Awake, one on" entries={awakeWith(1)} lit="backup" />
        <Case mark={mark} title="Keep Awake, three on" entries={awakeWith(3)} />
        <Case mark={mark} title="Wi-Fi: only one can be on" entries={WIFI} />
      </Grid>
    </Preview>
  );
};

//
// Entries.
//

const OPTIONS = { group: "Desktop/Menu marks", size: [1690, 520] as [number, number], padding: 24, background: "sunken" as const };

export const Now = entry("Now: a check mark", () => <Page mark={undefined} />, OPTIONS);

export const AtIcon = entry("A: a disc at the icon", () => <Page mark="disc" />, OPTIONS);

export const Switches = entry("B: a small switch", () => <Page mark="switch" />, OPTIONS);

export const Boxes = entry("C: a checkbox", () => <Page mark="box" />, OPTIONS);

export const Words = entry("D: a word", () => <Page mark="word" />, OPTIONS);

export const Dots = entry("E: a dot", () => <Page mark="dot" />, OPTIONS);
