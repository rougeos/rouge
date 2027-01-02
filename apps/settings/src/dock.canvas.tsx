// The Dock's page in the whole Settings window, over made-up values (T3184). The switch above the
// window and the Dock under it are the canvas's own: they show what the page's values would do.
// A full Dock holds more apps and draws them as small as it takes to fit the window's width.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { AppIcon, Column, Preview, Row, SegmentedControl } from "@rouge-kit/components";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { accounts, accountsService, appReopening, keyboard, networkAt, sound } from "@rouge-kit/system";
import { bluetoothAt } from "@rouge-kit/system/bluetooth";
import { DRAWN, EDGE, layoutDock, type DockMetrics } from "../../../desktop/apps/shell-dock/src/dockGeometry.ts";
import { approvedIconFakes, approvedIconFile } from "../../../kit/packages/components/canvas/approvedIcons.ts";
import { Settings, type SettingsProps } from "./settings.tsx";
import { useAccount } from "./useAccount.ts";
import { useBatteryStatus } from "./useBatteryStatus.ts";
import { useDockSettings } from "./useDockSettings.ts";
import { useReopening } from "./useReopening.ts";

//
// Constants.
//

const WINDOW = { width: 980, height: 680 };
const SMALLEST_WINDOW = { width: 720, height: 480 };
// Room for the window's shadow.
const ROOM = 48;
// The switch above the window and the Dock under it, with the gaps.
const DOCK = 124;
const AIDS = 40 + 12 + DOCK;
const PAGE = { group: "Apps/Settings", size: [WINDOW.width + 2 * ROOM, WINDOW.height + 2 * ROOM], padding: ROOM, background: "sunken" } as const;

// No service is reached: what has a place is given one that is not there, and the rest is faked.
const refuse = async () => { throw new Error("The canvas changes nothing."); };
const NONE = "/nowhere";
const SERVICES = {
  sleep: { interface: "com.rougeos.Sleep", socket: { path: NONE } },
  output: sound.output,
  accounts, accountsService,
  answersService: { save: refuse },
  network: networkAt({ file: NONE, socket: NONE }),
  bluetooth: bluetoothAt({ file: NONE, socket: NONE }),
  keyboardSettings: keyboard.settings,
  reopeningSettings: appReopening.settings,
  environmentsService: { create: refuse, rename: refuse, setColor: refuse, setFolders: refuse },
  linksService: { link: refuse, unlink: refuse },
};

const APPS = ["Files", "Browser", "Mail", "Messages", "Calendar", "Notes", "Photos", "Music", "Terminal", "Settings"] as const;

/** As many more as a full Dock holds: they fit at the smallest size, and not at the usual one. */
const CROWD = [...APPS, ...APPS];

const nothing = () => {};

/** The Dock's own proportions (dockGeometry.ts). */
const metricsOf = (tile: number): DockMetrics => {
  const space = Math.round(tile / 4);
  return { tile, gap: space, inset: space, radius: Math.round(tile * 11 / 48) + space };
};

const widthOf = (apps: readonly string[], tile: number): number => layoutDock(apps.map((_, i) => `${i}`), metricsOf(tile)).width;

/** The size the Dock draws at: the chosen one, or the largest at which the apps fit. */
const drawnSize = (apps: readonly string[], chosen: number): number => {
  let tile = chosen;
  while (widthOf(apps, tile) > WINDOW.width - 2 * EDGE) {
    tile -= 1;
  }
  return tile;
};

const OTHERS: readonly Fake[] = [
  fake(useAccount, () => ({ isAdministrator: true, hasDevMode: false, isChecking: false, onRetry: nothing })),
  fake(useBatteryStatus, () => ({
    status: "battery", level: 82, state: "discharging", timeToEmpty: 18000, timeToFull: undefined, health: 97, chargeCycles: 41,
  })),
  fake(useReopening, () => ({ isOn: true, isUnavailable: false, refusal: undefined, onChange: nothing })),
];

//
// Props.
//

interface SampleProps {
  readonly area?: "general" | "dock";
  readonly windowSize?: { readonly width: number; readonly height: number };
  readonly size?: number;
  readonly isInitiallyHiding?: boolean;
  /** More apps than fit the Dock at the usual size. */
  readonly isCrowded?: boolean;
  /** Draws the Dock under the window. */
  readonly hasDock?: boolean;
}

interface SampleDockProps {
  readonly apps: readonly (typeof APPS)[number][];
  readonly size: number;
  readonly isHiding: boolean;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-3
  items-center
`;

const Controls = tiwi(Row)`
  items-center
  gap-3
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

// As high as the largest Dock, so that nothing moves as the size changes.
const Below = tiwi(Column)`
  h-[112px]
  items-center
  justify-end
`;

const Tile = tiwi.view`
  relative
`;

// The icon's art has room round it, so its picture is drawn past the tile, as the Dock draws it.
const Picture = tiwi.view`
  absolute
`;

const Bar = tiwi(Row)`
  items-center
  justify-center
  corner-continuous
  bg-chrome
  shadow-menu
  border-hairline
  border-line-1
`;

//
// Component.
//

/** The Dock at the size it draws, as large as on the screen. */
const SampleDock: FC<SampleDockProps> = props => {
  const { apps, size, isHiding } = props;
  const { gap, radius } = metricsOf(size);
  const side = size * DRAWN;
  const margin = (size - side) / 2;

  return (
    <Below role="none">
      {isHiding ? <Caption testID="sample-hidden">Hidden until the pointer is at the screen’s edge</Caption> : (
        <Bar role="group" aria-label="Sample Dock" testID="sample-dock" style={{ w: widthOf(apps, size), h: size + 2 * gap, gap, radius }}>
          {apps.map((app, i) => (
            <Tile key={i} role="none" style={{ w: size, h: size }}>
              <Picture role="none" style={{ abs: [margin, margin], w: side, h: side }}><AppIcon icon={approvedIconFile(app)} size={side} /></Picture>
            </Tile>
          ))}
        </Bar>
      )}
    </Below>
  );
};

/** The window with the page's values kept here, so that the slider and the switch work. */
const Sample: FC<SampleProps> = props => {
  const { area = "dock", windowSize = WINDOW, size: sizeGiven = 48, isInitiallyHiding = false, isCrowded = false, hasDock = false } = props;
  const [size, setSize] = useState(sizeGiven);
  const [isHiding, setHiding] = useState(isInitiallyHiding);
  const [saved] = useState(() => ({ area, size: undefined }) as unknown as SettingsProps["saved"]);
  const apps = isCrowded ? CROWD : APPS;
  const drawn = drawnSize(apps, size);

  return (
    <Fakes fakes={[
      ...OTHERS,
      ...approvedIconFakes(),
      fake(useDockSettings, () => ({ size, smallest: 32, largest: 72, isHiding, isFull: drawn < size, onSize: setSize, onHiding: setHiding })),
    ]}>
      <Page role="none">
        <Settings {...SERVICES} saved={saved} canvasSize={windowSize} hasDockPage />
        {hasDock && <SampleDock apps={apps} size={drawn} isHiding={isHiding} />}
      </Page>
    </Fakes>
  );
};

const TryIt: FC = () => {
  const [from, setFrom] = useState<"general" | "dock">("general");
  const [room, setRoom] = useState<"free" | "full">("free");

  return (
    <Page role="none">
      <Controls role="none">
        <Caption>Start on</Caption>
        <SegmentedControl label="Start on" value={from} testID="sample-from" onChange={setFrom}
          options={[{ value: "general", label: "General" }, { value: "dock", label: "Dock" }]} />
        <Caption>Room in the Dock</Caption>
        <SegmentedControl label="Room in the Dock" value={room} testID="sample-room" onChange={setRoom}
          options={[{ value: "free", label: "Free" }, { value: "full", label: "Full" }]} />
      </Controls>
      <Sample key={from} area={from} isCrowded={room === "full"} hasDock />
    </Page>
  );
};

//
// Entries.
//

export const Try = entry("Dock: the way there", () => <TryIt />, {
  ...PAGE, size: [WINDOW.width + 2 * ROOM, WINDOW.height + 2 * ROOM + AIDS], moving: true,
});

export const AtRest = entry("Dock: the page", () => <Preview><Sample /></Preview>, PAGE);

export const Hidden = entry("Dock: hidden until wanted", () => <Preview><Sample isInitiallyHiding /></Preview>, PAGE);

export const Full = entry("Dock: full", () => <Preview><Sample size={64} isCrowded hasDock /></Preview>, {
  ...PAGE, size: [WINDOW.width + 2 * ROOM, WINDOW.height + 2 * ROOM + DOCK],
});

export const Small = entry("Dock: the window at its smallest", () => <Preview><Sample windowSize={SMALLEST_WINDOW} size={64} isCrowded /></Preview>, {
  ...PAGE, size: [SMALLEST_WINDOW.width + 2 * ROOM, SMALLEST_WINDOW.height + 2 * ROOM],
});
