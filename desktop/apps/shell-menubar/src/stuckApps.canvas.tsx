// The apps that do not answer, in the bar (T662), over fakes of the controllers: the bar as it is with the
// app in front stuck, with another behind, with both, and the button's menu. Made-up apps.
import type { FC } from "react";
import { entry, runNow } from "@rouge-kit/canvas";
import { Column, Preview, Row } from "@rouge-kit/components";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { bluetoothFixture, fixtureHeadphones } from "@rouge-kit/shell-controls/bluetoothFixture";
import { soundFixture } from "@rouge-kit/shell-controls/soundFixture";
import { useBluetooth } from "@rouge-kit/shell-controls/useBluetooth";
import { useSound } from "@rouge-kit/shell-controls/useSound";
import { useWifi } from "@rouge-kit/shell-controls/useWifi";
import { useBattery } from "@rouge-kit/shell-db/battery";
import { useDoNotDisturb, useHasNewNotices } from "@rouge-kit/shell-notices";
import { tiwi } from "@rouge-kit/style";
import { readAppMenuRows } from "@rouge-kit/system";
import { PLAIN_BAR } from "./barShape.ts";
import { StuckAppsItem } from "./stuckAppsItem.tsx";
import { TopBar } from "./topBar.tsx";
import { useAppMenus } from "./useAppMenus.ts";
import { useAppName } from "./useAppName.ts";
import { useAppNameMenu } from "./useAppNameMenu.ts";
import { useAppStatusIcons } from "./useAppStatusIcons.ts";
import { useClock } from "./useClock.ts";
import { useDesktops } from "./useDesktops.ts";
import { useFocusedApp } from "./useFocusedApp.ts";
import { useRecording } from "./useRecording.ts";
import { useStuckApps, type StuckApp } from "./useStuckApps.ts";

//
// Constants.
//

const NOW = runNow(Date.UTC(2026, 0, 15, 16, 40)).getTime();

const stuck = (key: string, name: string, isInFront: boolean): StuckApp => ({ key, name, packageName: undefined, icon: undefined, isInFront });
const NOTES = stuck("app org.example.Notes", "Notes", true);
const PHOTOS = stuck("app org.example.Photos", "Photos", false);

const CASES: readonly (readonly [label: string, apps: readonly StuckApp[]])[] = [
  ["Every app answers", []],
  ["The app in front does not answer", [NOTES]],
  ["Another one does not", [PHOTOS]],
  ["Both", [NOTES, PHOTOS]],
];

const fakesOf = (apps: readonly StuckApp[]): readonly Fake[] => [
  fake(useStuckApps, () => ({ apps, onAskFront: () => undefined, onForceQuit: () => undefined })),
  fake(useFocusedApp, () => ({ app: { appId: "org.example.Notes", title: "Notes" } })),
  fake(useAppName, () => ({ name: "Notes" })),
  fake(useAppNameMenu, () => ({ window: 1, isFullScreen: false, onLeaveFullScreen: () => undefined, canQuit: true, onHide: () => undefined, onHideOthers: () => undefined, onShowAll: () => undefined, onQuit: () => undefined })),
  fake(useAppMenus, () => ({
    id: "canvas",
    titles: readAppMenuRows(["File", "Edit", "View"].map((title, i) => ({ id: i + 1, title, isMenu: true }))),
    open: undefined,
    onOpenChange: () => undefined,
    choose: () => undefined,
  })),
  fake(useDesktops, () => ({ row: { all: [1], inSight: 1 }, go: () => undefined })),
  fake(useClock, () => ({ now: NOW, offset: 0 })),
  fake(useBattery, () => ({ battery: { percentage: 82, state: "discharging", timeToEmpty: undefined, timeToFull: undefined } })),
  fake(useWifi, () => ({ shown: { kind: "joined", name: "Home", bars: 3, internet: "usual" }, isOn: true, cable: undefined, isHeldOff: false, rows: [], isBusy: false, failure: undefined, question: undefined, setOn: () => undefined, join: () => undefined })),
  fake(useAppStatusIcons, () => ({ icons: [] })),
  fake(useRecording, () => ({ state: "quiet", recorders: [], spoken: undefined })),
  fake(useBluetooth, () => bluetoothFixture([fixtureHeadphones])),
  fake(useSound, () => soundFixture()),
  fake(useDoNotDisturb, () => ({ isOn: false, set: () => undefined })),
  fake(useHasNewNotices, () => false),
];

//
// Style.
//

const Page = tiwi(Column)`
  gap-3
`;

const Label = tiwi.text`
  text-xs
  text-secondary
`;

const Strip = tiwi(Column)`
  w-[900px]
`;

const Open = tiwi(Row)`
  justify-end
  w-[900px]
  h-[220px]
  bg-black
`;

//
// Component.
//

const Bars: FC = () => (
  <Page>
    {CASES.map(([label, apps]) => (
      <Strip key={label}>
        <Label>{label}</Label>
        <Fakes fakes={[...fakesOf(apps)]}>
          <Preview><TopBar shape={PLAIN_BAR} /></Preview>
        </Fakes>
      </Strip>
    ))}
    <Label>The button's menu</Label>
    <Fakes fakes={[...fakesOf([NOTES, PHOTOS])]}>
      <Open><Preview><StuckAppsItem isMenuInitiallyOpen testID="canvas-stuck" /></Preview></Open>
    </Fakes>
  </Page>
);

export const AppsThatDoNotAnswer = entry("Menu bar: an app that does not answer", () => <Bars />,
  { group: "Desktop/Menu bar", size: [932, 600], padding: 16, background: "sunken", now: NOW });
