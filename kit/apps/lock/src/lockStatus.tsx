// The locked screen's bar: what the computer says of itself, as signs, and the menu to put it to sleep, restart it
// or shut it down (T2219). Nothing in it says which network, which app or whose notification. Beside it is the
// way to somebody else, or everybody at the sign-in screen, which has no desktop to do what the menu says.
import type { FC } from "react";
import { PressableContext } from "@rouge-kit/components";
import { batteryLevel, keyboard, moon, network, power, rotateCw, wifi, wifiHigh, wifiLow, wifiOff, wifiZero, type Icon } from "@rouge-kit/icons";
import { t, type Text } from "@rouge-kit/intl";
import { LockBar, type LockBarItem } from "@rouge-kit/lock-look";
import { RecordingSign } from "@rouge-kit/shell-menubar/recordingSign";
import { useRecording } from "@rouge-kit/shell-menubar/useRecording";
import { tiwi } from "@rouge-kit/style";
import type { BatteryCharge } from "./useBattery.ts";
import { askToStart, type LockStart, type LockState } from "./lockLine.ts";
import { SignInPeople } from "./signInPeople.tsx";
import { SOMEBODY_ELSE, SomebodyElse } from "./somebodyElse.tsx";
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
  readonly state: LockState;
  /** By the sign-in name; undefined: somebody else, picked at the sign-in screen. */
  readonly onChoose: (user: string | undefined) => void;
}

//
// Style.
//

// The sign that the microphone is in use (D87), beside the bar and as tall, with no word of which program.
const Recording = tiwi.view`
  flex
  items-center
  h-8
`;

// While a menu is open the pointer is its own on the whole display, on a surface that lets it through elsewhere:
// a press on a row chooses it, and one beside them closes the menu and does nothing else.
const Outside = tiwi.view`
  absolute
  inset-0
`;

//
// Component.
//

export const LockStatus: FC<LockStatusProps> = props => {
  const { inset, battery, state, onChoose } = props;
  const { between, isResting, layout, leave, signIn } = state;
  const { connection } = useNetwork(!isResting);
  const { state: recording } = useRecording();
  const recordingLabel = recording === "recording" ? t`Microphone in use` : t`Microphone use not known`;
  const items = [
    ...(battery ? [batteryItem(battery)] : []),
    ...(connection ? [networkItem(connection)] : []),
    { kind: "status", testID: "lock-layout", icon: keyboard, label: t`Keyboard Layout: ${layout}`, text: layout },
    ...(signIn ? [] : [{
      kind: "menu", testID: "lock-power", trigger: power, label: t`Power`,
      entries: [
        { value: "sleep", label: t`Sleep`, icon: moon },
        { value: "restart", label: t`Restart`, icon: rotateCw },
        { value: "shutDown", label: t`Shut Down`, icon: power },
      ] satisfies { value: LockStart; label: Text; icon: Icon }[],
      onAction: what => askToStart(what as LockStart),
    } satisfies LockBarItem]),
  ] satisfies LockBarItem[];
  const hasOther = signIn === undefined && between?.hasOthers === true;
  const isChanging = between?.isChanging === true;
  const chooseOther = () => onChoose(undefined);
  const { keys, hasMenu } = useBarKeys([
    ...(hasOther && !isChanging ? [{ id: SOMEBODY_ELSE, onPress: chooseOther }] : []),
    ...items.filter(i => i.kind !== "status").map(i => ({ id: i.testID })),
  ], leave?.is === "asks");

  return (
    <>
      {hasMenu ? <Outside takesPointer role="none" testID="lock-outside" /> : undefined}
      <LockBar label={t`System`} testID="lock-controls" inset={inset} items={items} keys={keys} isResting={isResting}>
        {recording === "quiet" ? undefined : (
          <Recording role="status" aria-label={recordingLabel} testID="lock-recording">
            <RecordingSign isKnown={recording === "recording"} testID={`lock-recording-${recording}`} />
          </Recording>
        )}
        {signIn ? <SignInPeople signIn={signIn} onChoose={onChoose} /> : hasOther ? (
          <PressableContext.Provider value={{ hasKeys: keys.stop === SOMEBODY_ELSE }}>
            <SomebodyElse isDisabled={isChanging} onPress={chooseOther} />
          </PressableContext.Provider>
        ) : undefined}
      </LockBar>
    </>
  );
};
