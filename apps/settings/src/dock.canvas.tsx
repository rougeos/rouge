// The Dock's page in the whole Settings window, over made-up values (T3184). The switch above the
// window and the Dock under it are the canvas's own: they show what the page's values would do.
import { useState, type FC, type ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { AppIcon, Column, Preview, Row, SegmentedControl } from "@rouge-kit/components";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { accounts, accountsService, appReopening, keyboard, networkAt, sound } from "@rouge-kit/system";
import { bluetoothAt } from "@rouge-kit/system/bluetooth";
import { DRAWN } from "../../../desktop/apps/shell-dock/src/dockGeometry.ts";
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
const AIDS = 40 + 136;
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

const nothing = () => {};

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
  readonly isFull?: boolean;
  /** Drawn under the window, with the values of the page. */
  readonly children?: (size: number, isHiding: boolean) => ReactNode;
}

interface SampleDockProps {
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

/** The Dock at the chosen size, as large as on the screen. */
const SampleDock: FC<SampleDockProps> = props => {
  const { size, isHiding } = props;
  const inset = Math.round(size / 4);
  const side = size * DRAWN;
  const margin = (size - side) / 2;

  return (
    <Below role="none">
      {isHiding ? <Caption>Hidden until the pointer is at the screen’s edge</Caption> : (
        <Bar role="none" style={{ w: APPS.length * (size + inset) + inset, h: size + 2 * inset, gap: inset, radius: Math.round(size * 0.48) }}>
          {APPS.map(app => (
            <Tile key={app} role="none" style={{ w: size, h: size }}>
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
  const { area = "dock", windowSize = WINDOW, size: sizeGiven = 48, isInitiallyHiding = false, isFull = false, children } = props;
  const [size, setSize] = useState(sizeGiven);
  const [isHiding, setHiding] = useState(isInitiallyHiding);
  const [saved] = useState(() => ({ area, size: undefined }) as unknown as SettingsProps["saved"]);

  return (
    <Fakes fakes={[
      ...OTHERS,
      ...approvedIconFakes(),
      fake(useDockSettings, () => ({ size, smallest: 32, largest: 72, isHiding, isFull, onSize: setSize, onHiding: setHiding })),
    ]}>
      <Page role="none">
        <Settings {...SERVICES} saved={saved} canvasSize={windowSize} hasDockPage />
        {children?.(size, isHiding)}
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
      <Sample key={from} area={from} isFull={room === "full"}>
        {(size, isHiding) => <SampleDock size={size} isHiding={isHiding} />}
      </Sample>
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

export const Full = entry("Dock: full", () => <Preview><Sample size={64} isFull /></Preview>, PAGE);

export const Small = entry("Dock: the window at its smallest", () => <Preview><Sample windowSize={SMALLEST_WINDOW} size={64} isFull /></Preview>, {
  ...PAGE, size: [SMALLEST_WINDOW.width + 2 * ROOM, SMALLEST_WINDOW.height + 2 * ROOM],
});
