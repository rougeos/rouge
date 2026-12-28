// The locked screen's bar: what the computer says of itself, as signs. Nothing in it opens (T2219), and
// nothing in it says which network, which app or whose notification.
import type { FC, ReactNode } from "react";
import { batteryLevel, keyboard, network, wifi, wifiHigh, wifiLow, wifiOff, wifiZero, type Icon } from "@rouge-kit/icons";
import { t, type Text } from "@rouge-kit/intl";
import { LockBar, type LockBarItem } from "@rouge-kit/lock-look";
import type { BatteryCharge } from "./useBattery.ts";
import { useNetwork, type Connection } from "./useNetwork.ts";

//
// Constants.
//

const BARS: Record<1 | 2 | 3, Icon> = { 1: wifiLow, 2: wifiHigh, 3: wifi };

function batteryItem({ level, state }: BatteryCharge): LockBarItem {
  const label = state === "charging" ? t`Battery ${level}%, charging`
    : state === "full" || state === "notCharging" ? t`Battery ${level}%, on power`
    : t`Battery ${level}%`;

  return { kind: "status", testID: "lock-battery", icon: batteryLevel(level, state === "charging"), label, text: t`${level}%` };
}

function networkItem(connection: Connection): LockBarItem {
  const [icon, label]: [Icon, Text] = connection.kind === "cable" ? [network, t`Ethernet: Connected`]
    : connection.kind === "wifi" ? [BARS[connection.bars], t`Wi-Fi: Connected`]
    : connection.kind === "wifiOff" ? [wifiOff, t`Wi-Fi: Off`]
    : [wifiZero, t`Wi-Fi: Not Connected`];

  return { kind: "status", testID: "lock-network", icon, label };
}

//
// Props.
//

interface LockStatusProps {
  readonly inset: number;
  readonly battery: BatteryCharge | undefined;
  /** What the keyboard types with. */
  readonly layout: string;
  readonly isResting: boolean;
  /** Beside the bar: the people of the sign-in screen. */
  readonly children: ReactNode;
}

//
// Component.
//

export const LockStatus: FC<LockStatusProps> = props => {
  const { inset, battery, layout, isResting, children } = props;
  const { connection } = useNetwork(!isResting);
  const items = [
    ...(battery ? [batteryItem(battery)] : []),
    ...(connection ? [networkItem(connection)] : []),
    { kind: "status", testID: "lock-layout", icon: keyboard, label: t`Keyboard Layout: ${layout}`, text: layout },
  ] satisfies LockBarItem[];

  return <LockBar label={t`System`} testID="lock-controls" inset={inset} items={items}>{children}</LockBar>;
};
