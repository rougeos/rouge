// The whole locked screen with the one look (T2743), in one state, over one picture. Every part is the lock
// program's own over made-up values.
import { useEffect, useRef, useState, type FC } from "react";
import { isSnapshot, runNow } from "@rouge-kit/canvas";
import { Column, Preview } from "@rouge-kit/components";
import { barInset, clockTop, dayTop, GlassLook, GoldBackground, inksByPlace, inksTogether, LockClock, LockDay, LockInk, personColor, PROMPT, promptTop, TIME_LOOK, type GlassVersion, type Ink, type InkText, type LockInkValue } from "@rouge-kit/lock-look";
import { fake, Fakes } from "@rouge-kit/react";
import { useRecording } from "@rouge-kit/shell-menubar/useRecording";
import { tiwi } from "@rouge-kit/style";
import type { LockState } from "../../../../desktop/apps/lock/src/lockLine.ts";
import { LockPassword } from "../../../../desktop/apps/lock/src/lockPassword.tsx";
import { LockScreen } from "../../../../desktop/apps/lock/src/lockScreen.tsx";
import { LockStatus, SCREEN } from "../../../../desktop/apps/lock/src/lockStatus.tsx";
import { lockTimeAt } from "../../../../desktop/apps/lock/src/lockTimeAt.ts";
import { useBarKeys, type BarKeysController } from "../../../../desktop/apps/lock/src/useBarKeys.ts";
import { useBattery } from "../../../../desktop/apps/lock/src/useBattery.ts";
import { useFieldHint } from "../../../../desktop/apps/lock/src/useFieldHint.ts";
import { useKnownNetworks } from "../../../../desktop/apps/lock/src/useKnownNetworks.ts";
import { useLevel } from "../../../../desktop/apps/lock/src/useLevel.ts";
import { useLockMove } from "../../../../desktop/apps/lock/src/useLockMove.ts";
import { useLockTime } from "../../../../desktop/apps/lock/src/useLockTime.ts";
import { useNetwork } from "../../../../desktop/apps/lock/src/useNetwork.ts";
import { useNow } from "../../../../desktop/apps/lock/src/useNow.ts";
import { usePerson, type LockedPerson } from "../../../../desktop/apps/lock/src/usePerson.ts";
import { useSceneMotion } from "../../../../desktop/apps/lock/src/useSceneMotion.ts";
import { useSlowCheck } from "../../../../desktop/apps/lock/src/useSlowCheck.ts";
import { useWait } from "../../../../desktop/apps/lock/src/useWait.ts";
import { UNDER } from "./lockInkPictures.ts";
import { LockLivePicture, type LivePicture } from "./lockLivePicture.tsx";

//
// Types.
//

export type ScreenState = "empty" | "typed" | "checking" | "refused" | "capsLock" | "wait" | "menu";

/** The texts on the picture: as shipped; turned light or dark each by its own place, or all together; or
 *  white always, with a shade of their shape. */
export type TextLook = "today" | "ownPlace" | "together" | "shade";

//
// Constants.
//

export const SCREEN_STATES: readonly ScreenState[] = ["empty", "typed", "checking", "refused", "capsLock", "wait", "menu"];
export const TEXT_LOOKS: readonly TextLook[] = ["today", "ownPlace", "together", "shade"];
const W = 1280;
const H = 800;
const PROMPT_TOP = promptTop(H, PROMPT.person + PROMPT.gap + PROMPT.field + PROMPT.message);
const PERSON: LockedPerson = { user: "ada", name: "Ada Brennan", color: "#3b82c4", isNameShared: false, isSignedIn: true, isSigningOut: false, hasUnsaved: false };
const NOW = runNow(new Date(2026, 2, 3, 10, 24));
const LOCKED: LockState = {
  number: 1, stage: "locked", isResting: false, hasMoves: false, isArriving: false, screens: ["eDP-1"], typed: 0, typings: 0, isCapsLockOn: false, layout: "English (US)", layouts: undefined, check: "ready", until: undefined, passwordSet: undefined,
  leave: undefined, join: undefined, signIn: undefined, between: undefined, question: undefined,
};
const STATES: Record<ScreenState, Partial<LockState>> = {
  empty: {},
  typed: { typed: 9 },
  checking: { typed: 9, check: "checking" },
  refused: { check: "wrong" },
  capsLock: { typed: 9, isCapsLockOn: true },
  wait: { check: "wait", until: 42 },
  menu: {},
};
const NETWORKS = ["Harbor", "Lantern Studio", "Ferry"].map((name, i) => ({
  key: name, name: { text: name, bytes: name }, security: "password" as const, bars: 3 as const, savedId: name, hasWrongPassword: false, isJoined: i === 0, isGone: false,
}));
const noop = () => undefined;
const SHADED: Ink = { isDark: false, shade: 1 };
const ALL_SHADED: Readonly<Record<InkText, Ink>> = { clock: SHADED, date: SHADED, name: SHADED, line: SHADED };
const WHITE: Ink = { isDark: false, shade: 0 };
const ALL_WHITE: Readonly<Record<InkText, Ink>> = { clock: WHITE, date: WHITE, name: WHITE, line: WHITE };

/** How the texts are drawn over a picture. Over the gold the turning ones are drawn as shipped. */
export const inkOver = (picture: LivePicture, text: TextLook, isStrong: boolean, isOpaque: boolean): LockInkValue | undefined => {
  if (text === "today") { return undefined; }
  const setting = isOpaque ? "opaque" : isStrong ? "contrast" : undefined;
  if (text === "shade") { return { inks: ALL_SHADED, setting }; }
  if (picture === "gold") { return setting ? { inks: ALL_WHITE, setting } : undefined; }
  return { inks: (text === "together" ? inksTogether : inksByPlace)(UNDER[picture]), setting };
};

//
// Controller.
//

/** The bar as the keys have opened the menu of the networks. */
const useOpened = (): BarKeysController => {
  const menuKeys = useRef(null);
  const [number, setNumber] = useState(0);
  useEffect(() => setNumber(1), []);
  return { keys: { stop: "lock-network", request: { stop: "lock-network", number }, menuKeys, room: SCREEN, onOpenChange: noop }, menu: "lock-network", highlight: undefined };
};

//
// Props.
//

interface LockOneLookScreenProps {
  readonly version: GlassVersion;
  readonly picture: LivePicture;
  readonly state: ScreenState;
  readonly hasOthers: boolean;
  readonly isStrong: boolean;
  readonly isOpaque: boolean;
  readonly isVeiled: boolean;
  readonly text: TextLook;
  /** On a sheet of several screens, each time needs a name of its own, or the gold draws one of them only;
   *  the screen is then put together here as the lock program does it, with the gold standing still. */
  readonly timeID?: string;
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

export const LockOneLookScreen: FC<LockOneLookScreenProps> = props => {
  const { version, picture, state, hasOthers, isStrong, isOpaque, isVeiled, text, timeID } = props;
  const between = hasOthers ? { hasField: true, hasOthers: true, isChanging: false, why: undefined } : undefined;
  const locked: LockState = { ...LOCKED, ...STATES[state], between };
  const time = lockTimeAt(NOW);
  const fakes = [
    fake(usePerson, () => ({ person: PERSON, isOnlyAccount: !hasOthers })),
    fake(useRecording, () => ({ state: "quiet" as const, recorders: [], spoken: undefined })),
    fake(useBattery, () => ({ battery: { level: 82, state: "discharging" as const } })),
    fake(useNetwork, () => ({ connection: { kind: "wifi" as const, bars: 3 as const } })),
    fake(useKnownNetworks, () => ({ rows: NETWORKS, look: "done" as const })),
    fake(useLockTime, (isShown: boolean) => (isShown ? lockTimeAt(NOW) : undefined)),
    fake(useNow, () => ({ now: NOW })),
    fake(useSceneMotion, () => ({ isMoving: !isSnapshot() })),
    fake(useWait, (until: number | undefined) => ({ left: until, isUnknown: false })),
    fake(useSlowCheck, () => ({ isSlow: false })),
    fake(useFieldHint, () => ({ isShown: false })),
    fake(useLevel, () => ({ change: undefined, isShown: false })),
    fake(useLockMove, () => ({ leaving: undefined })),
    ...(state === "menu" ? [fake(useBarKeys, useOpened)] : []),
  ];

  const id = timeID ?? "one-look-time";
  const gold = (part: "behind" | "front") => (
    <GoldBackground w={W} h={H} color={personColor("")} speed={1} density="medium" isFrozen veil={part === "behind" ? 0.3 : undefined} shapeOf={id} layer={part} timeLook={part === "front" ? TIME_LOOK : undefined} />
  );

  // `abs`: start, top, end, bottom.
  return (
    <LockInk.Provider value={inkOver(picture, text, isStrong, isOpaque)}>
      <GlassLook.Provider value={{ version, isOpaque, isStrong }}>
        <Fakes key={state === "menu" ? "menu" : "screen"} fakes={fakes}>
          <Preview>
            {picture === "gold" && timeID === undefined ? <LockScreen w={W} h={H} state={locked} isMain onSubmit={noop} onChoose={noop} /> : (
              <Whole role="none" testID={SCREEN} style={{ w: W, h: H }}>
                {picture === "gold" ? gold("behind") : <LockLivePicture picture={picture} w={W} h={H} isVeiled={isVeiled} />}
                <Across role="none" style={{ abs: [0, clockTop(H), 0, null] }}>
                  <LockClock label={time.time} timeID={id} minutes={time.minutes} hasMoves={false} />
                </Across>
                <Across role="none" style={{ abs: [0, clockTop(H) + dayTop(false), 0, null] }}>
                  <LockDay date={time.date} isLarge={false} />
                </Across>
                {picture === "gold" ? gold("front") : undefined}
                <LockPassword person={PERSON} top={PROMPT_TOP} state={locked} onSubmit={noop} />
                <LockStatus inset={barInset(16)} battery={{ level: 82, state: "discharging" }} isOnlyAccount={!hasOthers} state={locked} onChoose={noop} />
              </Whole>
            )}
          </Preview>
        </Fakes>
      </GlassLook.Provider>
    </LockInk.Provider>
  );
};
