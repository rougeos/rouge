// The whole locked screen with the password's field in one of the looks that are tried out (T2742),
// in one of the field's states, over one of four backgrounds. Every part is the lock program's own over
// made-up values.
import type { FC } from "react";
import { isSnapshot, runNow } from "@rouge-kit/canvas";
import { Column, Preview } from "@rouge-kit/components";
import { barInset, clockTop, dayTop, FieldLook, LockClock, LockDay, PROMPT, promptTop, type FieldLookKind } from "@rouge-kit/lock-look";
import { fake, Fakes } from "@rouge-kit/react";
import { useRecording } from "@rouge-kit/shell-menubar/useRecording";
import { tiwi } from "@rouge-kit/style";
import type { LockState } from "../../../../desktop/apps/lock/src/lockLine.ts";
import { LockPassword } from "../../../../desktop/apps/lock/src/lockPassword.tsx";
import { LockScreen } from "../../../../desktop/apps/lock/src/lockScreen.tsx";
import { LockStatus, SCREEN } from "../../../../desktop/apps/lock/src/lockStatus.tsx";
import { lockTimeAt } from "../../../../desktop/apps/lock/src/lockTimeAt.ts";
import { useBattery } from "../../../../desktop/apps/lock/src/useBattery.ts";
import { useFieldHint } from "../../../../desktop/apps/lock/src/useFieldHint.ts";
import { useLevel } from "../../../../desktop/apps/lock/src/useLevel.ts";
import { useLockMove } from "../../../../desktop/apps/lock/src/useLockMove.ts";
import { useLockTime } from "../../../../desktop/apps/lock/src/useLockTime.ts";
import { useNetwork } from "../../../../desktop/apps/lock/src/useNetwork.ts";
import { useNow } from "../../../../desktop/apps/lock/src/useNow.ts";
import { usePerson, type LockedPerson } from "../../../../desktop/apps/lock/src/usePerson.ts";
import { useSceneMotion } from "../../../../desktop/apps/lock/src/useSceneMotion.ts";
import { useSlowCheck } from "../../../../desktop/apps/lock/src/useSlowCheck.ts";
import { useWait } from "../../../../desktop/apps/lock/src/useWait.ts";
import { LockFieldWallpaper } from "./lockFieldWallpaper.tsx";

//
// Types.
//

export type FieldBackground = "gold" | "dark" | "bright" | "busy";
export type FieldState = "empty" | "typed" | "checking" | "refused" | "capsLock";

//
// Constants.
//

export const W = 1280;
export const H = 800;
export const PROMPT_TOP = promptTop(H, PROMPT.person + PROMPT.gap + PROMPT.field + PROMPT.message);

const PERSON: LockedPerson = { user: "ada", name: "Ada Brennan", color: "#3b82c4", isNameShared: false, isSignedIn: true, isSigningOut: false, hasUnsaved: false };
const NOW = runNow(new Date(2026, 2, 3, 10, 24));
const LOCKED: LockState = {
  number: 1, stage: "locked", isResting: false, hasMoves: false, screens: ["eDP-1"], typed: 0, typings: 0, isCapsLockOn: false, layout: "English (US)", layouts: undefined, check: "ready", until: undefined, passwordSet: undefined,
  leave: undefined, join: undefined, signIn: undefined, between: undefined, question: undefined,
};
const STATES: Record<FieldState, Partial<LockState>> = {
  empty: {},
  typed: { typed: 9 },
  checking: { typed: 9, check: "checking" },
  refused: { check: "wrong" },
  capsLock: { typed: 9, isCapsLockOn: true },
};

const noop = () => undefined;
const FAKES = [
  fake(usePerson, () => ({ person: PERSON, isOnlyAccount: true })),
  fake(useRecording, () => ({ state: "quiet" as const, recorders: [], spoken: undefined })),
  fake(useBattery, () => ({ battery: { level: 82, state: "discharging" as const } })),
  fake(useNetwork, () => ({ connection: { kind: "wifi" as const, bars: 3 as const } })),
  fake(useLockTime, (isShown: boolean) => (isShown ? lockTimeAt(NOW) : undefined)),
  fake(useNow, () => ({ now: NOW })),
  fake(useSceneMotion, () => ({ isMoving: !isSnapshot() })),
  fake(useWait, (until: number | undefined) => ({ left: until, isUnknown: false })),
  fake(useSlowCheck, () => ({ isSlow: false })),
  fake(useFieldHint, () => ({ isShown: false })),
  fake(useLevel, () => ({ change: undefined, isShown: false })),
  fake(useLockMove, () => ({ leaving: undefined })),
];

//
// Props.
//

interface LockFieldScreenProps {
  readonly look: FieldLookKind;
  readonly background: FieldBackground;
  readonly state: FieldState;
  /** As with reduced transparency. */
  readonly isOpaque?: boolean;
  /** As with increased contrast. */
  readonly isStrong?: boolean;
  /** For measuring: the field without its letters and dots. */
  readonly isBlank?: boolean;
}

//
// Style.
//

const Whole = tiwi.view`
  relative
  overflow-hidden
`;

const Across = tiwi(Column)`
  absolute
  items-center
`;

//
// Component.
//

export const LockFieldScreen: FC<LockFieldScreenProps> = props => {
  const { look, background, state, isOpaque = false, isStrong = false, isBlank } = props;
  const locked: LockState = { ...LOCKED, ...STATES[state] };
  const time = lockTimeAt(NOW);

  // `abs`: start, top, end, bottom.
  return (
    <FieldLook.Provider value={{ kind: look, isOpaque, isStrong, isBlank }}>
      <Fakes fakes={FAKES}>
        <Preview>
          {background === "gold" ? <LockScreen w={W} h={H} state={locked} isMain onSubmit={noop} onChoose={noop} /> : (
            <Whole role="none" testID={SCREEN} style={{ w: W, h: H }}>
              <LockFieldWallpaper kind={background} w={W} h={H} />
              <Across role="none" style={{ abs: [0, clockTop(H), 0, null] }}>
                <LockClock label={time.time} timeID="lock-time" minutes={time.minutes} hasMoves={false} />
              </Across>
              <Across role="none" style={{ abs: [0, clockTop(H) + dayTop(false), 0, null] }}>
                <LockDay date={time.date} isLarge={false} />
              </Across>
              <LockPassword person={PERSON} top={PROMPT_TOP} state={locked} onSubmit={noop} />
              <LockStatus inset={barInset(16)} battery={{ level: 82, state: "discharging" }} isOnlyAccount state={locked} onChoose={noop} />
            </Whole>
          )}
        </Preview>
      </Fakes>
    </FieldLook.Provider>
  );
};
