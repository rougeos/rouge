// The locked screen's bar: what the computer says of itself, as signs, and the menu to put it to sleep, restart it
// or shut it down (T2219), and for a person with several keyboard layouts the menu of those (T2485). Nothing in it says which network, which app or whose notification, but for the menu of
// the networks that the computer has saved, after a press on their sign. Beside it is the way to somebody else, or
// everybody at the sign-in screen, whose one menu has Restart and Shut Down (T2455).
import { useRef, type FC } from "react";
import { PressableContext, type MenuEntry } from "@rouge-kit/components";
import { batteryLevel, keyboard, moon, network, power, rotateCw, wifi, wifiHigh, wifiLow, wifiOff, wifiZero, type Icon } from "@rouge-kit/icons";
import { t, type Text } from "@rouge-kit/intl";
import { LockBar, type LockBarItem } from "@rouge-kit/lock-look";
import { menuNote } from "@rouge-kit/shell-controls/menuNote";
import type { WifiRow } from "@rouge-kit/shell-controls/wifiModel";
import { RecordingSign } from "@rouge-kit/shell-menubar/recordingSign";
import { useRecording } from "@rouge-kit/shell-menubar/useRecording";
import { tiwi } from "@rouge-kit/style";
import type { BatteryCharge } from "./useBattery.ts";
import { askToJoin, askToStart, askToType, type LockStart, type LockState } from "./lockLine.ts";
import { SignInPeople } from "./signInPeople.tsx";
import { SOMEBODY_ELSE, SomebodyElse } from "./somebodyElse.tsx";
import { useBarKeys } from "./useBarKeys.ts";
import { asButton, asMenu, asSelected, useHeard } from "./useHeard.ts";
import { useKnownNetworks, type KnownNetworksController } from "./useKnownNetworks.ts";
import { useLayoutNames } from "./useLayoutNames.ts";
import { useNetwork, type Connection } from "./useNetwork.ts";

//
// Constants.
//

/** The `testID` of the screen's own element, which has all the others in it. */
export const SCREEN = "lock";

const NETWORK = "lock-network";
const LAYOUT = "lock-layout";
const POWER = "lock-power";
const BARS: Record<1 | 2 | 3, Icon> = { 1: wifiLow, 2: wifiHigh, 3: wifi };

function batteryItem({ level, state }: BatteryCharge): LockBarItem {
  const label = state === "charging" ? t`Battery ${level}%, charging`
    : state === "full" || state === "notCharging" ? t`Battery ${level}%, on power`
    : t`Battery ${level}%`;

  return { kind: "status", testID: "lock-battery", icon: batteryLevel(level, state === "charging", undefined, state === "full" || state === "notCharging"), label, text: t`${level}%` };
}

/** The desktop's rows of them (wifiMenu.ts of shell-controls), as far as they are for here. A row's place stands
 *  for it: nothing of a network is in an id. */
function networkEntries({ rows, look }: KnownNetworksController): MenuEntry[] {
  // Of two that look the same, the one with no password says so.
  const labelOf = ({ name: { text: name }, security }: WifiRow) =>
    security === "open" && rows.some(row => row.name.text === name && row.security !== "open") ? t.string`${name} (No Password)` : name;
  return rows.length === 0 ? [menuNote("none", look === "looking" ? t.string`Looking for Networks…`
    : look === "failed" ? t.string`Network Status Not Available` : t.string`No Known Networks`)]
    : rows.map((row, i) => ({
      value: String(i),
      label: labelOf(row),
      icon: BARS[row.bars],
      isChecked: row.isJoined,
      isDisabled: row.isGone,
    }));
}

function networkSign(connection: Connection, isJoining: boolean): { readonly icon: Icon; readonly label: Text } {
  const [icon, label]: [Icon, Text] = isJoining ? [wifiZero, t`Wi-Fi: Connecting…`]
    : connection.kind === "cable" ? [network, t`Ethernet: Connected`]
    : connection.kind === "wifi" ? [BARS[connection.bars], t`Wi-Fi: Connected`]
    : connection.kind === "wifiOff" ? [wifiOff, t`Wi-Fi: Off`]
    : [wifiZero, t`Wi-Fi: Not Connected`];

  return { icon, label };
}

//
// Props.
//

interface LockStatusProps {
  readonly inset: number;
  readonly battery: BatteryCharge | undefined;
  /** No other account: there is nobody else to go to, and no sign for it (T2595). */
  readonly isOnlyAccount: boolean;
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
  const { inset, battery, isOnlyAccount, state, onChoose } = props;
  const { between, isResting, join, layouts, leave, question, signIn } = state;
  const { connection } = useNetwork(!isResting);
  const { state: recording } = useRecording();
  const recordingLabel = recording === "recording" ? t`Microphone in use` : t`Microphone use not known`;
  const hasOther = signIn === undefined && between?.hasOthers === true && !isOnlyAccount;
  const isChanging = between?.isChanging === true;
  const chooseOther = () => onChoose(undefined);
  // Of a computer that could join one: not where it is on a cable, or Wi-Fi is off.
  const hasNetworks = signIn === undefined && (connection?.kind === "wifi" || connection?.kind === "none");
  const { keys, menu, highlight } = useBarKeys([
    ...(hasOther && !isChanging ? [{ id: SOMEBODY_ELSE, onPress: chooseOther }] : []),
    ...(hasNetworks ? [{ id: NETWORK }] : []),
    ...(layouts ? [{ id: LAYOUT }] : []),
    ...(signIn?.isBusy ? [] : [{ id: POWER }]),
  ], leave?.is === "asks" || question !== undefined, SCREEN);
  const known = useKnownNetworks(!isResting && menu === NETWORK);
  const { names } = useLayoutNames(layouts);
  const layout = layouts ? names[layouts.on] : state.layout;
  const sign = connection && networkSign(connection, hasNetworks && join === "goes");
  const items = [
    ...(battery ? [batteryItem(battery)] : []),
    ...(!sign ? [] : hasNetworks ? [{
      kind: "menu", testID: NETWORK, trigger: sign.icon, triggerLabel: sign.label, label: t`Wi-Fi`,
      entries: networkEntries(known),
      onAction: place => {
        const row = known.rows[Number(place)];
        if (row?.savedId !== undefined && !row.isJoined) {
          askToJoin(row.savedId);
        }
      },
    } satisfies LockBarItem] : [{ kind: "status", testID: NETWORK, ...sign } satisfies LockBarItem]),
    // Always there for a person with several: nobody types a password in another than they think. Who has one alone
    // knows it, but for the sign-in screen, whose layout is the computer's.
    ...(layouts ? [{
      kind: "menu", testID: LAYOUT, trigger: layout, triggerLabel: t`Keyboard Layout: ${layout}`, label: t`Keyboard Layout`,
      entries: names.map((name, place) => ({ value: String(place), label: name, isChecked: place === layouts.on })),
      onAction: place => askToType(Number(place)),
    } satisfies LockBarItem] : signIn ? [
      { kind: "status", testID: LAYOUT, icon: keyboard, label: t`Keyboard Layout: ${layout}`, text: layout } satisfies LockBarItem,
    ] : []),
    {
      kind: "menu", testID: POWER, trigger: power, label: t`Power`, isDisabled: signIn?.isBusy,
      entries: [
        ...(signIn ? [] : [{ value: "sleep" as const, label: t`Sleep`, icon: moon }]),
        { value: "restart", label: t`Restart`, icon: rotateCw },
        { value: "shutDown", label: t`Shut Down`, icon: power },
      ] satisfies { value: LockStart; label: Text; icon: Icon }[],
      onAction: what => askToStart(what as LockStart),
    } satisfies LockBarItem,
  ] satisfies LockBarItem[];
  // Where the keys are, in words. Back from the bar they are the field's.
  const wasOnBar = useRef(false);
  wasOnBar.current ||= keys.stop !== undefined;
  const at = items.find(item => item.testID === (menu ?? keys.stop));
  const entry = menu !== undefined && at?.kind === "menu" ? at.entries.find(e => "value" in e && e.value === highlight) : undefined;
  const marked = entry && "label" in entry ? entry : undefined;
  useHeard(
    isResting ? undefined
    : menu !== undefined ? marked && ("isChecked" in marked && marked.isChecked ? asSelected(marked.label) : marked.label)
    : keys.stop === SOMEBODY_ELSE ? asButton(t`Sign In as Someone Else`)
    : at?.kind === "menu" ? asMenu(at.triggerLabel ?? at.label)
    : wasOnBar.current && keys.stop === undefined ? t`Password`
    : undefined,
  );
  // With several, nobody types in another than they think.
  useHeard(isResting || !layouts ? undefined : t`Keyboard Layout: ${layout}`);
  const isRecordingSaid = recording !== "quiet" && (recording === "recording" || !signIn?.isNobodyIn);
  useHeard(isResting || !isRecordingSaid ? undefined : recordingLabel);

  return (
    <>
      {!isResting && menu !== undefined ? <Outside takesPointer role="none" testID="lock-outside" /> : undefined}
      <LockBar label={t`System`} testID="lock-controls" inset={inset} items={items} keys={keys} isResting={isResting}>
        {/* With nobody signed in, the sign-in screen's own user has nothing that could tell, so "not known" is
            left out. With anybody signed in behind it, it is said: the screen never claims silence for them. That
            something records is said always. */}
        {!isRecordingSaid ? undefined : (
          <Recording role="image" aria-label={recordingLabel} testID="lock-recording">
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
