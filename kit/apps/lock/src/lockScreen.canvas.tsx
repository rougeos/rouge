// The locked screen on the canvas, as its program draws it, over fakes of what it reads: each state the
// compositor can tell it of. The approved design beside it is the prototypes' "Lock screen: one person, a
// bar at the top right". Every value is made up.
import type { FC } from "react";
import { entry, isSnapshot } from "@rouge-kit/canvas";
import { fake, Fakes } from "@rouge-kit/react";
import type { SystemChange } from "@rouge-kit/shell-menubar/overlay";
import type { LockState } from "./lockLine.ts";
import { LockScreen } from "./lockScreen.tsx";
import { lockTimeAt } from "./lockTimeAt.ts";
import { useBattery } from "./useBattery.ts";
import { useLockTime } from "./useLockTime.ts";
import { useLevel } from "./useLevel.ts";
import { useNetwork } from "./useNetwork.ts";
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
  number: 1, stage: "locked", isResting: false, screens: ["eDP-1"], typed: 0, isCapsLockOn: false, layout: "English (US)", check: "ready", until: undefined, leave: undefined,
};

const noop = () => undefined;

const fakes = [
  fake(usePerson, () => ({ name: "Ada Brennan", color: "#3b82c4" })),
  fake(useBattery, () => ({ battery: { level: 82, state: "discharging" as const } })),
  fake(useNetwork, () => ({ connection: { kind: "wifi" as const, bars: 3 as const } })),
  fake(useLockTime, (isShown: boolean) => (isShown ? lockTimeAt(new Date(2026, 2, 3, 10, 24)) : undefined)),
  fake(useSceneMotion, () => ({ isMoving: !isSnapshot() })),
  fake(useWait, (until: number | undefined) => ({ left: until })),
  fake(useSlowCheck, () => ({ isSlow: false })),
];

//
// Props.
//

interface ScreenProps {
  readonly state?: Partial<LockState>;
  /** What a key has just changed. */
  readonly change?: SystemChange;
  readonly isOther?: boolean;
}

//
// Component.
//

const Screen: FC<ScreenProps> = props => {
  const { state, change, isOther } = props;

  return (
    <Fakes fakes={[...fakes, fake(useLevel, () => ({ change, isShown: change !== undefined }))]}>
      <LockScreen w={W} h={H} state={{ ...LOCKED, ...state }} isMain={!isOther} onSubmit={noop} />
    </Fakes>
  );
};

//
// Entries.
//

const OPTIONS = { group: GROUP, size: [W, H] as [number, number], padding: 0 };

export const Locked = entry("Locked", () => <Screen />, OPTIONS);
export const Typed = entry("Typed, with Caps Lock", () => <Screen state={{ typed: 7, isCapsLockOn: true }} />, OPTIONS);
export const Checking = entry("Checking", () => <Screen state={{ typed: 13, check: "checking" }} />, OPTIONS);
export const Incorrect = entry("Incorrect password", () => <Screen state={{ check: "wrong" }} />, OPTIONS);
export const WaitHours = entry("Too many attempts, hours left", () => <Screen state={{ check: "wait", until: 9600 }} />, OPTIONS);
export const WaitMinutes = entry("Too many attempts, minutes left", () => <Screen state={{ check: "wait", until: 290 }} />, OPTIONS);
export const WaitSeconds = entry("Too many attempts, seconds left", () => <Screen state={{ check: "wait", until: 42 }} />, OPTIONS);
export const Busy = entry("Busy with another check", () => <Screen state={{ check: "wait" }} />, OPTIONS);
export const Volume = entry("Volume, after its key", () => <Screen change={{ kind: "volume", level: 0.5625, isMuted: false }} />, OPTIONS);
export const Muted = entry("Volume, muted", () => <Screen change={{ kind: "volume", level: 0.5625, isMuted: true }} />, OPTIONS);
export const Brightness = entry("Brightness, after its key", () => <Screen change={{ kind: "brightness", level: 0.75 }} />, OPTIONS);
export const AskRestart = entry("The question before a restart", () => <Screen state={{ leave: { what: "restart", is: "asks", hasClosed: false } }} />, OPTIONS);
export const AskShutDown = entry("The question before a shutdown", () => <Screen state={{ leave: { what: "shutDown", is: "asks", hasClosed: false } }} />, OPTIONS);
export const Restarting = entry("Restarting", () => <Screen state={{ leave: { what: "restart", is: "goes", hasClosed: false } }} />, OPTIONS);
export const UnsavedWork = entry("No restart: apps have unsaved work", () => <Screen state={{ leave: { what: "restart", is: "work", hasClosed: true } }} />, OPTIONS);
export const OthersSignedIn = entry("No shutdown: others are signed in", () => <Screen state={{ leave: { what: "shutDown", is: "people", hasClosed: false } }} />, OPTIONS);
export const NoSleep = entry("It could not sleep", () => <Screen state={{ leave: { what: "sleep", is: "failed", hasClosed: false } }} />, OPTIONS);
export const Resting = entry("Nobody sees it: no time", () => <Screen state={{ isResting: true }} />, OPTIONS);
export const OtherDisplay = entry("Another display", () => <Screen isOther />, OPTIONS);
