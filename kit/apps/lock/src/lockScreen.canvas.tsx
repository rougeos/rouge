// The locked screen on the canvas, as its program draws it, over fakes of what it reads: each state the
// compositor can tell it of. The approved design beside it is the prototypes' "Lock screen: one person, a
// bar at the top right". Every value is made up.
import type { FC } from "react";
import { entry, isSnapshot } from "@rouge-kit/canvas";
import { fake, Fakes } from "@rouge-kit/react";
import { useBattery } from "@rouge-kit/system/battery";
import type { LockState } from "./lockLine.ts";
import { LockScreen } from "./lockScreen.tsx";
import { lockTimeAt } from "./lockTimeAt.ts";
import { useLockTime } from "./useLockTime.ts";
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
  number: 1, stage: "locked", isResting: false, screens: ["eDP-1"], typed: 0, typings: 0, isCapsLockOn: false, layout: "English (US)", check: "ready", until: undefined,
  signIn: undefined,
};

const noop = () => undefined;

const fakes = [
  fake(usePerson, () => ({ person: { user: "ada", name: "Ada Brennan", color: "#3b82c4", isNameShared: false, isSignedIn: true, isSigningOut: false, hasUnsaved: false } })),
  fake(useBattery, () => ({ battery: { level: 82, state: "discharging" as const } })),
  fake(useNetwork, () => ({ connection: { kind: "wifi" as const, bars: 3 as const } })),
  fake(useLockTime, (isShown: boolean) => (isShown ? lockTimeAt(new Date(2026, 2, 3, 10, 24)) : undefined)),
  fake(useSceneMotion, () => ({ isMoving: !isSnapshot() })),
  fake(useWait, (until: number | undefined) => ({ left: until, isUnknown: false })),
  fake(useSlowCheck, () => ({ isSlow: false })),
];

//
// Props.
//

interface ScreenProps {
  readonly state?: Partial<LockState>;
  readonly isOther?: boolean;
}

//
// Component.
//

const Screen: FC<ScreenProps> = props => {
  const { state, isOther } = props;

  return (
    <Fakes fakes={fakes}>
      <LockScreen w={W} h={H} state={{ ...LOCKED, ...state }} isMain={!isOther} onSubmit={noop} onChoose={noop} />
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
export const Resting = entry("Nobody sees it: no time", () => <Screen state={{ isResting: true }} />, OPTIONS);
export const OtherDisplay = entry("Another display", () => <Screen isOther />, OPTIONS);
