// The locked screen's bar: what the computer says of itself, as signs, and the menu to put it to sleep, restart it
// or shut it down (T2219). Nothing in it says which network, which app or whose notification.
import type { FC } from "react";
import { batteryLevel, keyboard, moon, network, power, rotateCw, wifi, wifiHigh, wifiLow, wifiOff, wifiZero, type Icon } from "@rouge-kit/icons";
import { t, type Text } from "@rouge-kit/intl";
import { LockBar, type LockBarItem } from "@rouge-kit/lock-look";
import type { BatteryCharge } from "./useBattery.ts";
import { askToStart, type LockStart } from "./lockLine.ts";
import { useBarKeys } from "./useBarKeys.ts";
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
  /** A question on the screen has the keys. */
  readonly isAsking: boolean;
}

//
// Component.
//

export const LockStatus: FC<LockStatusProps> = props => {
  const { inset, battery, layout, isResting, isAsking } = props;
  const { connection } = useNetwork(!isResting);
  const items = [
    ...(battery ? [batteryItem(battery)] : []),
    ...(connection ? [networkItem(connection)] : []),
    { kind: "status", testID: "lock-layout", icon: keyboard, label: t`Keyboard Layout: ${layout}`, text: layout },
    {
      kind: "menu", testID: "lock-power", trigger: power, label: t`Power`,
      entries: [
        { value: "sleep", label: t`Sleep`, icon: moon },
        { value: "restart", label: t`Restart`, icon: rotateCw },
        { value: "shutDown", label: t`Shut Down`, icon: power },
      ] satisfies { value: LockStart; label: Text; icon: Icon }[],
      onAction: what => askToStart(what as LockStart),
    },
  ] satisfies LockBarItem[];
  const keys = useBarKeys(items.filter(i => i.kind !== "status").map(i => ({ id: i.testID })), isAsking);

  return <LockBar label={t`System`} testID="lock-controls" inset={inset} items={items} keys={keys} />;
};
