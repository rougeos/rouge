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
import { useContext, useState, type FC, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { batteryMedium, moon, network as networkIcon, personArmsSpread, power, rotateCw, wifi } from "@rouge-kit/icons";
import { Icon, Row, Text } from "@rouge-kit/components";
import { Frost, LockBar, LockBarItems, type LockBarItem } from "@rouge-kit/lock-look";
import { strings } from "./strings.ts";

//
// Types.
//

export type LockMachine = "laptop" | "desktop";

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
  bg-material
  border-hairline
  border-line-1

  ${{
    frosted: "backdrop-material",
  }}
`;

const Status = tiwi(Row)`
  items-center
  gap-1.5
  px-2
  h-6
  text-primary
`;

//
// Component.
//

export const LockControls: FC<LockControlsProps> = props => {
  const { inset, isOneBar, machine = "laptop", children } = props;
  const isFrosted = useContext(Frost);
  const [layout, setLayout] = useState<string>(strings.layouts[0]);
  const [network, setNetwork] = useState<string>(strings.networks[0]);
  const [aids, setAids] = useState<readonly string[]>([]);
  const toggle = (v: string) => setAids(a => (a.includes(v) ? a.filter(x => x !== v) : [...a, v]));

  const status = (
    <>
      <Status role="image" aria-label={strings.network}><Icon icon={wifi} size={16} stroke={1.75} /></Status>
      <Status role="image" aria-label={strings.battery}>
        <Icon icon={batteryMedium} size={16} stroke={1.75} />
        <Text role="none">82%</Text>
      </Status>
    </>
  );
  const controls: LockBarItem[] = [
    {
      kind: "menu", label: strings.accessibility, testID: "lock-accessibility", trigger: personArmsSpread,
      entries: [strings.screenReader, strings.largerText, strings.highContrast, strings.onScreenKeyboard]
        .map(v => ({ value: v, label: v, isChecked: aids.includes(v) })),
      onAction: toggle,
    },
    {
      kind: "menu", label: strings.keyboardLayout, testID: "lock-layout", trigger: layout,
      triggerLabel: `${strings.keyboardLayout}: ${layout}`,
      entries: strings.layouts.map(v => ({ value: v, label: v, isChecked: v === layout })),
      onAction: setLayout,
    },
    {
      kind: "menu", label: strings.power, testID: "lock-power", trigger: power,
      entries: [
        { value: "sleep", label: strings.sleep, icon: moon },
        { value: "restart", label: strings.restart, icon: rotateCw },
        { value: "off", label: strings.shutDown, icon: power },
      ],
      onAction: () => undefined,
    },
  ];

  if (isOneBar) {
    const statusItems: LockBarItem[] = machine === "desktop"
      ? [{ kind: "status", label: strings.wired, testID: "lock-wired-tip", icon: networkIcon }]
      : [
          { kind: "status", label: strings.battery, testID: "lock-battery", icon: batteryMedium, text: "82%" },
          {
            kind: "menu", label: strings.wifi, testID: "lock-wifi", trigger: wifi,
            triggerLabel: `${strings.wifi}: ${network}`,
            entries: strings.networks.map(v => ({ value: v, label: v, isChecked: v === network })),
            onAction: setNetwork,
          },
        ];
    return (
      <LockBar label={strings.controls} testID="lock-controls" inset={inset} items={[...statusItems, ...controls]}>
        {children}
      </LockBar>
    );
  }
  return (
    <>
      <Pill $frosted={isFrosted} role="group" aria-label={strings.status} testID="lock-status" style={{ abs: [null, inset, inset, null] }}>
        {status}
      </Pill>
      <Pill $frosted={isFrosted} role="toolbar" aria-label={strings.controls} testID="lock-controls" style={{ abs: [null, null, inset, inset] }}>
        <LockBarItems items={controls} />
      </Pill>
    </>
  );
};
