// The locked screen on the canvas, as its program draws it, over fakes of what it reads: each state the
// compositor can tell it of. The approved design beside it is the prototypes' "Lock screen: one person, a
// bar at the top right". Every value is made up.
import { useEffect, useRef, useState, type FC } from "react";
import { entry, isSnapshot, runNow } from "@rouge-kit/canvas";
import { Preview } from "@rouge-kit/components";
import { SIGN_IN } from "@rouge-kit/lock-look";
import { fake, Fakes } from "@rouge-kit/react";
import type { WifiRow } from "@rouge-kit/shell-controls/wifiModel";
import type { SystemChange } from "@rouge-kit/shell-menubar/overlay";
import { NoticeBanner } from "@rouge-kit/shell-notices/noticeBanner";
import { noticeView } from "@rouge-kit/shell-notices/noticeView";
import { tiwi } from "@rouge-kit/style";
import type { Between, LockLayouts, LockState, PasswordSet } from "./lockLine.ts";
import { LockScreen } from "./lockScreen.tsx";
import { SCREEN } from "./lockStatus.tsx";
import { lockTimeAt } from "./lockTimeAt.ts";
import { useRecording } from "@rouge-kit/shell-menubar/useRecording";
import { useBarKeys, type BarKeysController } from "./useBarKeys.ts";
import { useBattery } from "./useBattery.ts";
import { useFieldHint } from "./useFieldHint.ts";
import { useKnownNetworks, type KnownNetworksController } from "./useKnownNetworks.ts";
import { useLockMove } from "./useLockMove.ts";
import { useLockTime } from "./useLockTime.ts";
import { useLayoutNames } from "./useLayoutNames.ts";
import { useLevel } from "./useLevel.ts";
import { useNetwork } from "./useNetwork.ts";
import { useNow } from "./useNow.ts";
import { usePerson } from "./usePerson.ts";
import { useSceneMotion } from "./useSceneMotion.ts";
import { useSlowCheck } from "./useSlowCheck.ts";
import { useWait } from "./useWait.ts";

//
// Constants.
//

const GROUP = "Desktop/Locked Screen";
const W = 1440;
const H = 900;

const LOCKED: LockState = {
  number: 1, stage: "locked", isResting: false, hasMoves: false, screens: ["eDP-1"], typed: 0, typings: 0, isCapsLockOn: false, layout: "English (US)", layouts: undefined, check: "ready", until: undefined, passwordSet: undefined,
  leave: undefined, join: undefined, signIn: undefined, between: undefined, question: undefined,
};
const BETWEEN: Between = { hasField: true, hasOthers: true, isChanging: false, why: undefined };

const NOW = runNow(new Date(2026, 2, 3, 10, 24));
const YESTERDAY: PasswordSet = { how: "administrator", time: new Date(2026, 2, 2, 14, 5).getTime() / 1000, by: "Eve" };
const LAYOUTS = { layout: "French", layouts: { names: ["English (US)", "French", "German (Switzerland)"], on: 1 } };

const noop = () => undefined;

const row = (name: string, bars: WifiRow["bars"], more?: Partial<WifiRow>): WifiRow => ({
  key: name, name: { text: name, bytes: name }, security: "password", bars, savedId: name, hasWrongPassword: false, isJoined: false, isGone: false, ...more,
});
const KNOWN: KnownNetworksController = { rows: [row("Harbor", 3, { isJoined: true }), row("Lantern Studio", 2), row("Ferry", 1, { isGone: true })], look: "done" };
const ALIKE: KnownNetworksController = { rows: [row("Lantern Studio", 3), { ...row("Lantern Studio", 2), key: "open", security: "open" }], look: "done" };

/** The bar as the keys have opened that menu. */
const useOpened = (menu: string): BarKeysController => {
  const menuKeys = useRef(null);
  const [number, setNumber] = useState(0);
  useEffect(() => setNumber(1), []);
  return { keys: { stop: menu, request: { stop: menu, number }, menuKeys, room: SCREEN, onOpenChange: noop }, menu, highlight: undefined };
};

const fakes = [
  fake(usePerson, () => ({ person: { user: "ada", name: "Ada Brennan", color: "#3b82c4", isNameShared: false, isSignedIn: true, isSigningOut: false, hasUnsaved: false } })),
  fake(useRecording, () => ({ state: "recording" as const, recorders: [], spoken: undefined })),
  fake(useBattery, () => ({ battery: { level: 82, state: "discharging" as const } })),
  fake(useNetwork, () => ({ connection: { kind: "wifi" as const, bars: 3 as const } })),
  fake(useLockTime, (isShown: boolean) => (isShown ? lockTimeAt(NOW) : undefined)),
  fake(useNow, () => ({ now: NOW })),
  fake(useLayoutNames, (layouts: LockLayouts | undefined) => ({ names: layouts?.names ?? [] })),
  fake(useSceneMotion, () => ({ isMoving: !isSnapshot() })),
  fake(useWait, (until: number | undefined) => ({ left: until, isUnknown: false })),
  fake(useSlowCheck, () => ({ isSlow: false })),
  fake(useFieldHint, (isWithout: boolean) => ({ isShown: isWithout })),
];

//
// Props.
//

interface ScreenProps {
  readonly state?: Partial<LockState>;
  /** What a key has just changed. */
  readonly change?: SystemChange;
  /** Given: there is a way to another person. */
  readonly between?: Partial<Between>;
  /** How far it is on its way into the desktop, 0 to 1. The compositor fades all of it over that. */
  readonly gone?: number;
  readonly isOther?: boolean;
  /** Given: the menu of the networks is open, with these. */
  readonly networks?: KnownNetworksController;
  /** The battery's charge, where it is not the usual one. */
  readonly charge?: number;
  /** The menu of the keyboard layouts is open. */
  readonly isChoosingLayout?: boolean;
}

const WARNED = noticeView({
  id: 1, kind: "battery", app: "", appKey: "", title: null, body: null, data: JSON.stringify({ percent: 10, minutes: 14, offPercent: 3 }), posted: NOW.getTime(), isSeen: 0,
}, new Map(), new Map(), NOW.getTime());

//
// Style.
//

const Over = tiwi.view`
  relative
  w-[1440px]
  h-[900px]
`;

// Where the desktop's banners are, under the locked screen's bar.
const Warning = tiwi.view`
  absolute
  top-[72px]
  end-8
  w-[360px]
`;

//
// Component.
//

const Screen: FC<ScreenProps> = props => {
  const { state, change, between, gone, isOther, networks, charge, isChoosingLayout } = props;
  const leaving = gone === undefined ? undefined : { ...SIGN_IN, at: gone, isFadedAround: true };
  const opened = networks ? [fake(useKnownNetworks, () => networks), fake(useBarKeys, () => useOpened("lock-network"))]
    : isChoosingLayout ? [fake(useBarKeys, () => useOpened("lock-layout"))] : [];

  return (
    <Fakes fakes={[...fakes, ...(charge === undefined ? [] : [fake(useBattery, () => ({ battery: { level: charge, state: "discharging" as const } }))]), fake(useLevel, () => ({ change, isShown: change !== undefined })), fake(useLockMove, () => ({ leaving })), ...opened]}>
      <Preview>
        <LockScreen w={W} h={H} state={{ ...LOCKED, ...state, between: between && { ...BETWEEN, ...between } }} isMain={!isOther} onSubmit={noop} onChoose={noop} />
      </Preview>
    </Fakes>
  );
};

//
// Entries.
//

const OPTIONS = { group: GROUP, size: [W, H] as [number, number], padding: 0 };

export const Locked = entry("Locked", () => <Screen />, OPTIONS);
export const LowBattery = entry("Low battery on the locked screen", () => (
  <Over role="none">
    <Screen charge={10} />
    <Warning role="none">
      <Fakes fakes={fakes}>
        <NoticeBanner notice={WARNED} hasKeyboard={false} testID="lock-battery-warning" onOpen={noop} onExpire={noop} onClear={noop} />
      </Fakes>
    </Warning>
  </Over>
), { ...OPTIONS, group: "Desktop/Battery Warning" });
export const Typed = entry("Typed, with Caps Lock", () => <Screen state={{ typed: 7, isCapsLockOn: true }} />, OPTIONS);
export const Checking = entry("Checking", () => <Screen state={{ typed: 13, check: "checking" }} />, OPTIONS);
export const Incorrect = entry("Incorrect password", () => <Screen state={{ check: "wrong" }} />, OPTIONS);
export const Changed = entry("Incorrect: an administrator changed it", () => <Screen state={{ check: "wrong", passwordSet: YESTERDAY }} />, OPTIONS);
export const ChangedByKey = entry("Incorrect: changed with the recovery key", () => <Screen state={{ check: "wrong", passwordSet: { ...YESTERDAY, how: "recoveryKey" } }} />, OPTIONS);
export const ChangedByRepair = entry("Incorrect: changed in a repair", () => <Screen state={{ check: "wrong", passwordSet: { ...YESTERDAY, how: "repair" } }} />, OPTIONS);
export const ChangedSomehow = entry("Incorrect: changed in a way that is not known", () => <Screen state={{ check: "wrong", passwordSet: { ...YESTERDAY, how: "unknown" } }} />, OPTIONS);
export const WaitHours = entry("Too many attempts, hours left", () => <Screen state={{ check: "wait", until: 9600 }} />, OPTIONS);
export const WaitMinutes = entry("Too many attempts, minutes left", () => <Screen state={{ check: "wait", until: 290 }} />, OPTIONS);
export const WaitSeconds = entry("Too many attempts, seconds left", () => <Screen state={{ check: "wait", until: 42 }} />, OPTIONS);
export const Busy = entry("Busy with another check", () => <Screen state={{ check: "wait" }} />, OPTIONS);
export const Volume = entry("Volume, after its key", () => <Screen change={{ kind: "volume", level: 0.5625, isMuted: false }} />, OPTIONS);
export const Muted = entry("Volume, muted", () => <Screen change={{ kind: "volume", level: 0.5625, isMuted: true }} />, OPTIONS);
export const Brightness = entry("Brightness, after its key", () => <Screen change={{ kind: "brightness", level: 0.75 }} />, OPTIONS);
export const AskRestart = entry("The question before a restart", () => <Screen state={{ leave: { what: "restart", is: "asks", hasClosed: false, signedIn: undefined } }} />, OPTIONS);
export const AskShutDown = entry("The question before a shutdown", () => <Screen state={{ leave: { what: "shutDown", is: "asks", hasClosed: false, signedIn: undefined } }} />, OPTIONS);
export const Restarting = entry("Restarting", () => <Screen state={{ leave: { what: "restart", is: "goes", hasClosed: false, signedIn: undefined } }} />, OPTIONS);
export const UnsavedWork = entry("No restart: apps are still open", () => <Screen state={{ leave: { what: "restart", is: "work", hasClosed: true, signedIn: undefined } }} />, OPTIONS);
export const OthersSignedIn = entry("No shutdown: others are signed in", () => <Screen state={{ leave: { what: "shutDown", is: "people", hasClosed: false, signedIn: undefined } }} />, OPTIONS);
export const NoSleep = entry("It could not sleep", () => <Screen state={{ leave: { what: "sleep", is: "failed", hasClosed: false, signedIn: undefined } }} />, OPTIONS);
export const Networks = entry("The networks that it knows", () => <Screen networks={KNOWN} />, OPTIONS);
export const NoNetworks = entry("It knows no network near by", () => <Screen networks={{ rows: [], look: "done" }} />, OPTIONS);
export const AlikeNetworks = entry("Two networks of one name", () => <Screen networks={ALIKE} />, OPTIONS);
export const SeveralLayouts = entry("Several keyboard layouts", () => <Screen state={LAYOUTS} />, OPTIONS);
export const ChooseLayout = entry("The keyboard layouts to choose from", () => <Screen state={LAYOUTS} isChoosingLayout />, OPTIONS);
export const Joining = entry("Joining a network", () => <Screen state={{ join: "goes" }} />, OPTIONS);
export const NotJoined = entry("The network could not be joined", () => <Screen state={{ join: "failed" }} />, OPTIONS);
export const Resting = entry("Nobody sees it: no time", () => <Screen state={{ isResting: true }} />, OPTIONS);
export const OtherDisplay = entry("Another display", () => <Screen isOther />, OPTIONS);

export const HalfGone = entry("Half way into the desktop", () => <Screen gone={0.5} />, OPTIONS);
export const Gone = entry("While the desktop is open: as the next lock begins", () => <Screen gone={1} state={{ stage: "open", isResting: true }} />, OPTIONS);

export const Others = entry("Somebody else can come", () => <Screen between={{}} />, OPTIONS);
export const Unpicked = entry("Nobody picked it: no field", () => <Screen between={{ hasField: false }} />, OPTIONS);
export const Changing = entry("Somebody else is asked for", () => <Screen state={{ check: "wait" }} between={{ hasField: false, isChanging: true }} />, OPTIONS);
export const Silent = entry("The change came to nothing: no answer", () => <Screen state={{ check: "cannot" }} between={{ hasField: false, why: "silent" }} />, OPTIONS);
export const NoRoom = entry("The change came to nothing: memory", () => <Screen state={{ check: "cannot" }} between={{ why: "memory" }} />, OPTIONS);
export const CannotChange = entry("The change came to nothing", () => <Screen state={{ check: "cannot" }} between={{ why: "error" }} />, OPTIONS);
export const BusyChange = entry("Busy with another change", () => <Screen state={{ check: "wait" }} between={{}} />, OPTIONS);
