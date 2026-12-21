// The controls at the lock screen's edges (T205), on the popup material so that the library's
// buttons read in both appearances over any background: at the bottom end, accessibility, the
// keyboard layout and power, each a menu (power: Sleep, Restart, Shut Down, there in every state of
// the screen, so nobody is ever stuck); at the top end, the network and the battery, which say
// their state and open nothing. Accessibility is the figure with arms spread (T310; the open
// hand before), as macOS's universal access figure. The power menu's items have icons (T310).
//
// Layout D (T232, a trial asked for on T205) puts everything in one bar at the top right instead:
// the battery, then the Wi-Fi (a menu of the networks in reach, T310), accessibility, the keyboard
// layout and power; nothing at the bottom. On a desktop (T310) there is no battery, and a wired
// network is a plain icon that opens nothing. What it is given (the other people's pictures) stands to its left, outside it, as tall as
// the bar, whose controls are as far from its top and bottom as from its ends (T310).
import { useState, type FC, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { batteryMedium, cable, ethernetPort, globe, moon, network as networkIcon, personArmsSpread, power, rotateCw, wifi } from "@rouge-kit/icons";
import { Button, Icon, IconButton, Menu, Row, Text } from "@rouge-kit/components";
import { strings } from "./strings.ts";

//
// Types.
//

export type LockMachine = "laptop" | "desktop";

/** The wired network's icon, while it is being chosen (T310). */
export type WiredIcon = "port" | "network" | "cable" | "globe";

//
// Props.
//

interface LockControlsProps {
  /** Distance from the screen's edges (more on a screen with rounded corners). */
  readonly inset: number;
  /** All in one bar at the top right (layout D), `children` to its left. */
  readonly isOneBar: boolean;
  /** Layout D: a laptop (a battery, Wi-Fi) or a desktop (no battery, a wired network). */
  readonly machine?: LockMachine;
  /** A desktop's wired network: which icon draws it. */
  readonly wiredIcon?: WiredIcon;
  readonly children?: ReactNode;
}

//
// Style.
//

const Pill = tiwi(Row)`
  absolute
  items-center
  gap-1
  p-1
  rounded-full
  corner-continuous
  bg-frosted-2
  backdrop-blur-popup
  border-hairline
  border-line-1
`;

// Layout D: the other people, then the bar, at the top right.
const Corner = tiwi(Row)`
  absolute
  items-center
  gap-2
`;

// The battery's own padding is the bar's at its start (T310): 12 pt before it, 4 after.
const OneBar = tiwi(Row)`
  h-8
  items-center
  gap-1
  pr-1
  rounded-full
  corner-continuous
  bg-frosted-2
  backdrop-blur-popup
  border-hairline
  border-line-1
`;

const Status = tiwi(Row)`
  items-center
  gap-1.5
  px-2
  h-6
  text-primary
`;

// The bar's first status (the battery, or the wired network on a desktop): 12 pt before it, 4 after.
const BarStatus = tiwi(Row)`
  items-center
  gap-1.5
  pl-3
  pr-1
  h-6
  text-primary
`;

//
// Component.
//

export const LockControls: FC<LockControlsProps> = props => {
  const { inset, isOneBar, machine = "laptop", wiredIcon = "network", children } = props;
  const wired = { port: ethernetPort, network: networkIcon, cable, globe }[wiredIcon];
  const [layout, setLayout] = useState<string>(strings.layouts[0]);
  const [network, setNetwork] = useState<string>(strings.networks[0]);
  const [aids, setAids] = useState<readonly string[]>([]);
  const toggle = (v: string) => setAids(a => (a.includes(v) ? a.filter(x => x !== v) : [...a, v]));

  const battery = (
    <>
      <Icon icon={batteryMedium} size={16} stroke={1.75} />
      <Text role="none">82%</Text>
    </>
  );
  const status = (
    <>
      <Status role="image" aria-label={strings.network}><Icon icon={wifi} size={16} stroke={1.75} /></Status>
      <Status role="image" aria-label={strings.battery}>{battery}</Status>
    </>
  );
  const controls = (
    <>
      <Menu
        label={strings.accessibility}
        align="end"
        entries={[strings.screenReader, strings.largerText, strings.highContrast, strings.onScreenKeyboard].map(v => ({ value: v, label: v, isChecked: aids.includes(v) }))}
        testID="lock-accessibility"
        trigger={<IconButton icon={personArmsSpread} label={strings.accessibility} isRound />}
        onAction={toggle}
      />
      <Menu
        label={strings.keyboardLayout}
        align="end"
        entries={strings.layouts.map(v => ({ value: v, label: v, isChecked: v === layout }))}
        testID="lock-layout"
        trigger={<Button isPill label={`${strings.keyboardLayout}: ${layout}`}>{layout}</Button>}
        onAction={setLayout}
      />
      <Menu
        label={strings.power}
        align="end"
        entries={[{ value: "sleep", label: strings.sleep, icon: moon }, { value: "restart", label: strings.restart, icon: rotateCw }, { value: "off", label: strings.shutDown, icon: power }]}
        testID="lock-power"
        trigger={<IconButton icon={power} label={strings.power} isRound />}
        onAction={() => undefined}
      />
    </>
  );

  if (isOneBar) {
    return (
      <Corner role="none" style={{ abs: [null, inset, inset, null] }}>
        {children}
        <OneBar role="toolbar" aria-label={strings.controls} testID="lock-controls">
          {machine === "laptop" ? <BarStatus role="image" aria-label={strings.battery}>{battery}</BarStatus> : <BarStatus role="image" aria-label={strings.wired}><Icon icon={wired} size={16} stroke={1.75} /></BarStatus>}
          {machine === "desktop" ? null : <Menu
            label={strings.wifi}
            align="end"
            entries={strings.networks.map(v => ({ value: v, label: v, isChecked: v === network }))}
            testID="lock-wifi"
            trigger={<IconButton icon={wifi} label={`${strings.wifi}: ${network}`} isRound />}
            onAction={setNetwork}
          />}
          {controls}
        </OneBar>
      </Corner>
    );
  }
  return (
    <>
      <Pill role="group" aria-label={strings.status} testID="lock-status" style={{ abs: [null, inset, inset, null] }}>
        {status}
      </Pill>
      <Pill role="toolbar" aria-label={strings.controls} testID="lock-controls" style={{ abs: [null, null, inset, inset] }}>
        {controls}
      </Pill>
    </>
  );
};
