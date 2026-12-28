// The icons of apps in the bar on the canvas (T2301), over a fake of their controller: beside the
// system's own items, which they must not be taken for, with every kind of picture an app may send.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Preview } from "@rouge-kit/components";
import { decodedImage, fake, Fakes, type DecodedImage } from "@rouge-kit/react";
import { bluetoothFixture, fixtureHeadphones } from "@rouge-kit/shell-controls/bluetoothFixture";
import { useBluetooth } from "@rouge-kit/shell-controls/useBluetooth";
import { tiwi } from "@rouge-kit/style";
import { readAppMenuRows } from "@rouge-kit/system";
import { AppStatusItems } from "./appStatusItems.tsx";
import { BluetoothStatus } from "./bluetoothStatus.tsx";
import { pictureOnBlack } from "./pictureOnBlack.ts";
import { AppStatusItem } from "./appStatusItem.tsx";
import { AppStatusRest } from "./appStatusRest.tsx";
import { useAppStatusIcons, type AppStatusIcon } from "./useAppStatusIcons.ts";
import { useAppStatusMenu, type AppStatusMenuController } from "./useAppStatusMenu.ts";

//
// Constants.
//

type Color = readonly [number, number, number];

const BLUE: Color = [42, 130, 246];
const GREEN: Color = [60, 190, 110];
const WHITE: Color = [250, 250, 250];
// What an app sends that has only a light bar in mind.
const DARK: Color = [40, 40, 44];

const SIDE = 48;

//
// Fixtures.
//

/** A picture as an app sends one, through what the bar does with it: a disc, or bars like a signal's. */
function drawn(shape: "disc" | "bars", [red, green, blue]: Color): DecodedImage | undefined {
  const rgba = new Uint8Array(SIDE * SIDE * 4);
  for (let y = 0; y < SIDE; y++) {
    for (let x = 0; x < SIDE; x++) {
      const isIn = shape === "disc"
        ? Math.hypot(x - 23.5, y - 23.5) < 21
        : x % 12 < 8 && SIDE - y < 10 + Math.floor(x / 12) * 11;
      rgba.set([red, green, blue, isIn ? 255 : 0], (y * SIDE + x) * 4);
    }
  }
  const made = decodedImage(pictureOnBlack({ width: SIDE, height: SIDE, rgba }));
  return made.kind === "decoded" ? made.image : undefined;
}

const icon = (id: number, name: string, picture: DecodedImage | undefined, more: Partial<AppStatusIcon> = {}): AppStatusIcon =>
  ({ id, appId: `org.example.App${id}`, name, appIcon: undefined, picture, title: undefined, wantsAttention: false, ...more });

const every = () => [
  icon(5, "Harbor Chat", drawn("disc", BLUE), { title: "2 new messages", wantsAttention: true }),
  icon(4, "Field Sync", drawn("disc", GREEN)),
  icon(3, "Night Radio", drawn("disc", DARK)),
  icon(2, "Signal Meter", drawn("bars", WHITE)),
  icon(1, "No Picture", undefined),
];

const severalOfOne = () => [
  icon(-1, "Mail Box", undefined, { title: "Work" }),
  icon(-2, "Mail Box", undefined, { title: "The archive of everything that was ever sent to this address" }),
];

type App = AppStatusMenuController["app"];

const NO_ROWS: App = { state: "none", rows: [] };
const ROWS: App = {
  state: "ready",
  rows: readAppMenuRows([
    { id: 1, title: "2 New Messages" },
    { id: 2, isSeparator: true },
    { id: 3, title: "Status", isMenu: true, items: [{ id: 4, title: "Available", isMarked: true }, { id: 5, title: "Away" }] },
    { id: 6, title: "Mute Notifications", isMarked: true, shortcut: ["Control", "Shift", "m"] },
    { id: 7, title: "Check for Updates", isDisabled: true },
    { id: 8, title: "Quit Harbor Chat" },
  ]),
};

const menuFixture = (app: App, hasWindow = false, hasQuitFailed = false): AppStatusMenuController =>
  ({ app, isReady: true, hasWindow, hasQuitFailed, onMenuOpenChange: () => undefined, open: () => undefined, quit: () => undefined, quitByForce: () => undefined, press: () => undefined });

const many = () => Array.from({ length: 11 }, (_, i) => icon(20 - i, `App ${20 - i}`, drawn("disc", i % 2 ? GREEN : BLUE)));

//
// Props.
//

interface CaseProps {
  readonly make: () => readonly AppStatusIcon[];
}

interface MenuCaseProps {
  readonly app: App;
  readonly hasWindow?: boolean;
  readonly hasQuitFailed?: boolean;
}

//
// Style.
//

const Bar = tiwi.view`
  flex
  flex-row
  items-center
  justify-end
  gap-3
  w-[420px]
  h-7
  px-4
  bg-black
`;

//
// Component.
//

const Case: FC<CaseProps> = props => {
  const { make } = props;
  const [icons] = useState(make);
  return (
    <Preview>
      <Fakes fakes={[fake(useAppStatusIcons, () => ({ icons })), fake(useAppStatusMenu, () => menuFixture(ROWS)), fake(useBluetooth, () => bluetoothFixture([fixtureHeadphones]))]}>
        <Bar role="none" appearance="dark">
          <AppStatusItems />
          <BluetoothStatus />
        </Bar>
      </Fakes>
    </Preview>
  );
};

const MenuCase: FC<MenuCaseProps> = props => {
  const { app, hasWindow, hasQuitFailed } = props;
  const [chat] = useState(() => every()[0]!);
  return (
    <Preview>
      <Fakes fakes={[fake(useAppStatusMenu, () => menuFixture(app, hasWindow, hasQuitFailed))]}>
        <Bar role="none" appearance="dark">
          <AppStatusItem icon={chat} isMenuInitiallyOpen testID="menu-bar-app" />
        </Bar>
      </Fakes>
    </Preview>
  );
};

const RestCase: FC = () => {
  const [icons] = useState(() => [...every(), ...severalOfOne()]);
  return (
    <Preview>
      <Bar role="none" appearance="dark">
        <AppStatusRest icons={icons} isMenuInitiallyOpen onPick={() => undefined} />
      </Bar>
    </Preview>
  );
};

//
// Entries.
//

const OPTIONS = { group: "Desktop/Icons of apps", size: [468, 76] as [number, number], padding: 24, background: "sunken" as const };

export const EveryKind = entry("Every kind of picture", () => <Case make={every} />, OPTIONS);

export const One = entry("One app", () => <Case make={() => every().slice(1, 2)} />, OPTIONS);

export const Many = entry("More than are drawn", () => <Case make={many} />, OPTIONS);

export const None = entry("No app has one", () => <Case make={() => []} />, OPTIONS);

const MENU = { ...OPTIONS, size: [468, 360] as [number, number] };

export const OwnRows = entry("Menu: ours, and the app's rows", () => <MenuCase app={ROWS} />, MENU);

export const NoRows = entry("Menu: an app with none", () => <MenuCase app={NO_ROWS} />, MENU);

export const Silent = entry("Menu: an app that is not answering", () => <MenuCase app={{ state: "silent", rows: [] }} />, MENU);

export const WithWindow = entry("Menu: an app with a window", () => <MenuCase app={NO_ROWS} hasWindow />, MENU);

export const QuitFailed = entry("Menu: an app that goes on", () => <MenuCase app={NO_ROWS} hasQuitFailed />, MENU);

export const Rest = entry("Menu: those with no place", () => <RestCase />, MENU);
