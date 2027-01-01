// The sign-in screen on the canvas, as its program draws it, over fakes of what it reads: each state the
// compositor can tell it of. The approved design is in the prototypes' "Lock screen: one person, a bar at the
// top right", with three and eight people. A press on a person chooses them, as the compositor does. Every
// value is made up.
import { useState, type FC } from "react";
import { entry, isSnapshot, runNow } from "@rouge-kit/canvas";
import { fake, Fakes } from "@rouge-kit/react";
import type { LockLeave, LockState, PasswordSet, SignIn, SignInPerson } from "./lockLine.ts";
import { LockScreen } from "./lockScreen.tsx";
import { lockTimeAt } from "./lockTimeAt.ts";
import { useBattery } from "./useBattery.ts";
import { useFieldHint } from "./useFieldHint.ts";
import { useLockTime } from "./useLockTime.ts";
import { useNetwork } from "./useNetwork.ts";
import { useNow } from "./useNow.ts";
import { useSceneMotion } from "./useSceneMotion.ts";
import { useSlowCheck } from "./useSlowCheck.ts";
import { useWait } from "./useWait.ts";

//
// Constants.
//

const W = 1440;
const H = 900;

const READY: LockState = {
  number: 1, stage: "locked", isResting: false, hasMoves: false, isArriving: false, screens: ["eDP-1"], typed: 0, typings: 0, isCapsLockOn: false, layout: "English (US)", layouts: undefined, check: "ready", until: undefined, passwordSet: undefined,
  leave: undefined, join: undefined, signIn: undefined, between: undefined, question: undefined, readerTurn: undefined,
};

const person = (user: string, name: string): SignInPerson => ({ user, name, isNameShared: false, isSignedIn: false, isSigningOut: false, hasUnsaved: false, isFromEarlierVersion: false });
const ADA = person("ada", "Ada Brennan");
const PEOPLE = [ADA, { ...person("mei", "Mei Tanaka"), isSignedIn: true }, person("tom", "Tom Okafor")];
const MANY = [...PEOPLE, person("ines", "Inês Duarte"), person("jonas", "Jonas Weber"), person("lea", "Léa Martin"), person("sam", "Sam Whitfield")];

const SAME = [ADA, { ...person("tom", "Tom Okafor"), isNameShared: true }, { ...person("tom2", "Tom Okafor"), isNameShared: true }];

/** What was started in the bar's menu. */
const left = (what: LockLeave["what"], is: LockLeave["is"], signedIn?: LockLeave["signedIn"]) => ({ leave: { what, is, hasClosed: false, signedIn } });
const NOW = runNow(new Date(2026, 2, 3, 10, 24));
const YESTERDAY: PasswordSet = { how: "administrator", time: new Date(2026, 2, 2, 14, 5).getTime() / 1000, by: "Eve" };
const LONG_AGO: PasswordSet = { how: "administrator", time: new Date(2026, 0, 28, 14, 5).getTime() / 1000, by: "Bartholomew Montgomery Featherstonehaugh" };

const noop = () => undefined;

const fakes = [
  fake(useBattery, () => ({ battery: { level: 82, state: "discharging" as const } })),
  fake(useNetwork, () => ({ connection: { kind: "wifi" as const, bars: 3 as const } })),
  fake(useLockTime, (isShown: boolean) => (isShown ? lockTimeAt(NOW) : undefined)),
  fake(useNow, () => ({ now: NOW })),
  fake(useSceneMotion, () => ({ isMoving: !isSnapshot() })),
  fake(useWait, (until: number | undefined) => ({ left: until, isUnknown: false })),
  fake(useSlowCheck, () => ({ isSlow: false })),
  fake(useFieldHint, () => ({ isShown: false })),
];

//
// Props.
//

interface ScreenProps {
  readonly people?: readonly SignInPerson[];
  /** By the sign-in name; `nobody`: nobody is. */
  readonly first?: string;
  readonly state?: Partial<LockState>;
  readonly signIn?: Partial<SignIn>;
}

//
// Component.
//

const Screen: FC<ScreenProps> = props => {
  const { people = PEOPLE, first = "ada", state, signIn } = props;
  const [chosen, setChosen] = useState<string | undefined>(first);
  const isChosen = people.some(p => p.user === chosen);
  const isNobodyIn = people.every(p => !p.isSignedIn && !p.isSigningOut);
  const whole: SignIn = { people, isNobodyIn, chosen: isChosen ? chosen : undefined, hasField: isChosen, canContinue: false, isStarting: false, isBusy: false, why: undefined, ...signIn };

  return (
    <Fakes fakes={fakes}>
      <LockScreen w={W} h={H} state={{ ...READY, ...state, signIn: whole }} isMain onSubmit={noop} onChoose={setChosen} />
    </Fakes>
  );
};

//
// Entries.
//

const OPTIONS = { group: "Desktop/Sign-In Screen", size: [W, H] as [number, number], padding: 0 };

export const One = entry("One person", () => <Screen people={[ADA]} />, OPTIONS);
export const Several = entry("Several people", () => <Screen />, OPTIONS);
export const Many = entry("More people than pictures", () => <Screen people={MANY} first="lea" />, OPTIONS);
export const Nobody = entry("Nobody chosen", () => <Screen first="nobody" />, OPTIONS);
export const SignedIn = entry("Somebody who is signed in", () => <Screen first="mei" />, OPTIONS);
export const Continue = entry("Somebody whose own locked screen can be brought", () => <Screen first="mei" signIn={{ hasField: false, canContinue: true }} />, OPTIONS);
export const SameName = entry("Two people of the same name", () => <Screen people={SAME} first="tom2" />, OPTIONS);
export const EarlierVersion = entry("Made by an earlier version", () => <Screen people={[{ ...ADA, isFromEarlierVersion: true }, ...PEOPLE.slice(1)]} signIn={{ hasField: false }} />, OPTIONS);
export const SigningOut = entry("Being signed out", () => <Screen people={[{ ...ADA, isSignedIn: false, isSigningOut: true }]} signIn={{ hasField: false }} />, OPTIONS);
export const Unsaved = entry("Not everything was saved", () => <Screen people={[{ ...ADA, hasUnsaved: true }]} />, OPTIONS);
export const Typed = entry("Typed", () => <Screen state={{ typed: 7 }} />, OPTIONS);
export const Checking = entry("Checking", () => <Screen state={{ typed: 13, check: "checking" }} signIn={{ isBusy: true }} />, OPTIONS);
export const Starting = entry("Signing in", () => <Screen state={{ typed: 13, check: "checking" }} signIn={{ isStarting: true, isBusy: true }} />, OPTIONS);
export const Incorrect = entry("Incorrect password", () => <Screen state={{ check: "wrong" }} />, OPTIONS);
export const Changed = entry("Incorrect: an administrator changed it", () => <Screen state={{ check: "wrong", passwordSet: YESTERDAY }} />, OPTIONS);
export const ChangedLong = entry("Incorrect: changed long ago, by a long name", () => <Screen state={{ check: "wrong", passwordSet: LONG_AGO }} />, OPTIONS);
export const Wait = entry("Too many attempts", () => <Screen state={{ check: "wait", until: 42 }} />, OPTIONS);
export const WaitClosing = entry("Refused: still signing out", () => <Screen state={{ check: "wait" }} signIn={{ why: "closing" }} />, OPTIONS);
export const Memory = entry("Refused: memory", () => <Screen state={{ check: "cannot" }} signIn={{ why: "memory" }} />, OPTIONS);
export const Space = entry("Refused: a full disk", () => <Screen state={{ check: "cannot" }} signIn={{ why: "space" }} />, OPTIONS);
export const Account = entry("Refused: a damaged account", () => <Screen state={{ check: "cannot" }} signIn={{ why: "image" }} />, OPTIONS);
export const Desktop = entry("Refused: the desktop did not start", () => <Screen state={{ check: "cannot" }} signIn={{ why: "desktop" }} />, OPTIONS);
export const Unknown = entry("Refused: a word that is not known", () => <Screen state={{ check: "cannot" }} signIn={{ why: "moon" }} />, OPTIONS);
export const AskRestart = entry("The question before a restart", () => <Screen state={left("restart", "asks")} />, OPTIONS);
export const NoRestart = entry("No restart: people are signed in", () => <Screen state={left("restart", "people", { people: PEOPLE.slice(1), others: 1 })} />, OPTIONS);
export const Held = entry("No shutdown: the computer has to finish something", () => <Screen state={left("shutDown", "held")} />, OPTIONS);
export const Restarting = entry("Restarting", () => <Screen state={left("restart", "begun")} />, OPTIONS);
