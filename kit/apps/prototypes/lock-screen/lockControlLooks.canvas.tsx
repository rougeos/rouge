// The lock screen's controls, today's look beside three softer ones (T2595). Every control is the lock
// program's own (apps/lock) over made-up values; only the look of the bar differs (lock-look, barLook.ts).
// With one person there is nobody else to go to, and no sign for it (owner, 2026-12-30). With several,
// their pictures stand beside the bar as in the lock screen's design round (T310, barPeople.tsx).
// The dark background is the shipped screen; the bright and the busy ones are pictures drawn for this
// comparison. The pointer over a control changes nothing (D62).
import { useEffect, useRef, useState, type FC } from "react";
import { entry, isSnapshot, knob, runNow, useKnobs } from "@rouge-kit/canvas";
import { Column, Preview, Row } from "@rouge-kit/components";
import { BarLook, barInset, clockTop, dayTop, LockClock, LockDay, personColor, PROMPT, promptTop, type BarLookKind, type BarLookValue } from "@rouge-kit/lock-look";
import { fake, Fakes } from "@rouge-kit/react";
import type { WifiRow } from "@rouge-kit/shell-controls/wifiModel";
import { useRecording } from "@rouge-kit/shell-menubar/useRecording";
import { tiwi } from "@rouge-kit/style";
import type { LockLayouts, LockState, SignIn } from "../../lock/src/lockLine.ts";
import { LockPassword } from "../../lock/src/lockPassword.tsx";
import { LockScreen } from "../../lock/src/lockScreen.tsx";
import { LockStatus, SCREEN } from "../../lock/src/lockStatus.tsx";
import { lockTimeAt } from "../../lock/src/lockTimeAt.ts";
import { useBarKeys, type BarKeysController } from "../../lock/src/useBarKeys.ts";
import { useBattery } from "../../lock/src/useBattery.ts";
import { useFieldHint } from "../../lock/src/useFieldHint.ts";
import { useKnownNetworks, type KnownNetworksController } from "../../lock/src/useKnownNetworks.ts";
import { useLayoutNames } from "../../lock/src/useLayoutNames.ts";
import { useLevel } from "../../lock/src/useLevel.ts";
import { useLockMove } from "../../lock/src/useLockMove.ts";
import { useLockTime } from "../../lock/src/useLockTime.ts";
import { useNetwork } from "../../lock/src/useNetwork.ts";
import { useNow } from "../../lock/src/useNow.ts";
import { usePerson, type LockedPerson } from "../../lock/src/usePerson.ts";
import { useSceneMotion } from "../../lock/src/useSceneMotion.ts";
import { useSlowCheck } from "../../lock/src/useSlowCheck.ts";
import { useWait } from "../../lock/src/useWait.ts";
import { BarPeople } from "./barPeople.tsx";
import { ControlLooksWallpaper } from "./controlLooksWallpaper.tsx";
import { usersOf } from "./users.ts";

//
// Constants.
//

const GROUP = "Prototypes/Lock controls (T2595)";
const W = 1280;
const H = 800;
const PROMPT_HEIGHT = PROMPT.person + PROMPT.gap + PROMPT.field + PROMPT.message;

const LOOKS: readonly { readonly kind: BarLookKind; readonly name: string }[] = [
  { kind: "today", name: "A: today" },
  { kind: "clear", name: "B: setup's soft controls" },
  { kind: "smoke", name: "C: dark smoke" },
  { kind: "plain", name: "D: today's color, softer shape" },
];

const LAYOUTS: LockLayouts = { names: ["English (US)", "French", "German (Switzerland)"], on: 0 };
const LOCKED: LockState = {
  number: 1, stage: "locked", isResting: false, hasMoves: false, screens: ["eDP-1"], typed: 5, typings: 0, isCapsLockOn: false, layout: "English (US)", layouts: LAYOUTS, check: "ready", until: undefined, passwordSet: undefined,
  leave: undefined, join: undefined, signIn: undefined, between: { hasField: true, hasOthers: false, isChanging: false, why: undefined }, question: undefined,
};
/** How many people the computer has, to choose from. */
const COUNTS = [1, 2, 3, 5] as const;
/** The one who locked the screen: first of the made-up people, and signed in. */
const PERSON: LockedPerson = { user: "ada", name: "Ada Brennan", color: "#3b82c4", isNameShared: false, isSignedIn: true, isSigningOut: false, hasUnsaved: false };

const signInPerson = ({ id, name, isSignedIn }: ReturnType<typeof usersOf>[number]) => ({ user: id, name, isNameShared: false, isSignedIn, isSigningOut: false, hasUnsaved: false });

const NOW = runNow(new Date(2026, 2, 3, 10, 24));
const row = (name: string, bars: WifiRow["bars"], more?: Partial<WifiRow>): WifiRow => ({
  key: name, name: { text: name, bytes: name }, security: "password", bars, savedId: name, hasWrongPassword: false, isJoined: false, isGone: false, ...more,
});
const KNOWN: KnownNetworksController = { rows: [row("Harbor", 3, { isJoined: true }), row("Lantern Studio", 2), row("Ferry", 1, { isGone: true })], look: "done" };

const noop = () => undefined;

/** The bar as its keys have it: on `stop`, and with `menu`'s menu opened. */
const useStaged = (stop: string | undefined, menu: string | undefined): BarKeysController => {
  const menuKeys = useRef(null);
  const [number, setNumber] = useState(0);
  useEffect(() => setNumber(menu ? 1 : 0), [menu]);
  return { keys: { stop: menu ?? stop, request: menu && number ? { stop: menu, number } : undefined, menuKeys, room: SCREEN, onOpenChange: noop }, menu };
};

const fakes = (person: LockedPerson, stop?: string, menu?: string) => [
  fake(useBarKeys, () => useStaged(stop, menu)),
  fake(useKnownNetworks, () => KNOWN),
  fake(usePerson, () => ({ person })),
  fake(useRecording, () => ({ state: "quiet" as const, recorders: [], spoken: undefined })),
  fake(useBattery, () => ({ battery: { level: 82, state: "discharging" as const } })),
  fake(useNetwork, () => ({ connection: { kind: "wifi" as const, bars: 3 as const } })),
  fake(useLockTime, (isShown: boolean) => (isShown ? lockTimeAt(NOW) : undefined)),
  fake(useNow, () => ({ now: NOW })),
  fake(useLayoutNames, (layouts: LockLayouts | undefined) => ({ names: layouts?.names ?? [] })),
  fake(useSceneMotion, () => ({ isMoving: !isSnapshot() })),
  fake(useWait, (until: number | undefined) => ({ left: until, isUnknown: false })),
  fake(useSlowCheck, () => ({ isSlow: false })),
  fake(useFieldHint, (isWithout: boolean) => ({ isShown: isWithout })),
  fake(useLevel, () => ({ change: undefined, isShown: false })),
  fake(useLockMove, () => ({ leaving: undefined })),
];

//
// Props.
//

interface ScreenProps {
  readonly look: BarLookKind;
  readonly wallpaper: "gold" | "bright" | "busy";
  readonly menu: "none" | "wifi" | "layout" | "power";
  readonly isSignIn: boolean;
  readonly isOpaque: boolean;
  readonly isVeiled: boolean;
  /** How many people the computer has. */
  readonly count: number;
}

interface BarCaseProps {
  readonly look: BarLookValue;
  readonly wallpaper: ScreenProps["wallpaper"];
  readonly stop?: string;
  readonly count?: number;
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

const Sheet = tiwi(Column)`
  gap-2
  p-4
`;

const Line = tiwi(Row)`
  items-center
  gap-2
`;

const Name = tiwi.text`
  w-52
  text-xs
  font-medium
  text-primary
`;

const Head = tiwi.text`
  w-[420px]
  text-xs
  text-secondary
`;

const Case = tiwi.view`
  relative
  w-[420px]
  h-24
  overflow-hidden
  bg-black
`;

//
// Component.
//

/** The whole screen. Over the gold it is the shipped one; over a picture, its parts in their places. A
 *  press on somebody's picture brings their name, their field and their color. */
const Screen: FC<ScreenProps> = props => {
  const { look, wallpaper, menu, isSignIn, isOpaque, isVeiled, count } = props;
  const [chosen, setChosen] = useState(0);
  const users = usersOf(count);
  const at = chosen < users.length ? chosen : 0;
  const user = users[at]!;
  const onChoose = (id: string | undefined) => setChosen(Math.max(0, users.findIndex(u => u.id === id)));
  // The sign-in screen's own pictures take their colors from the sign-in name, as the program does.
  const person: LockedPerson = { ...signInPerson(user), color: isSignIn ? personColor(user.id) : user.color };
  const state: LockState = isSignIn
    ? { ...LOCKED, signIn: { people: users.map(signInPerson), chosen: user.id, hasField: true, canContinue: false, isStarting: false, isBusy: false, why: undefined }, between: undefined }
    : LOCKED;
  const people = isSignIn || count === 1 ? undefined : <BarPeople users={users} chosen={at} onChoose={setChosen} />;
  const time = lockTimeAt(NOW);

  // `abs`: start, top, end, bottom.
  return (
    <BarLook.Provider value={{ kind: look, isOpaque, people }}>
      <Fakes fakes={fakes(person, undefined, menu === "none" ? undefined : `lock-${menu}`)}>
        <Preview>
          {wallpaper === "gold" ? <LockScreen w={W} h={H} state={state} isMain onSubmit={noop} onChoose={onChoose} /> : (
            <Whole role="none" testID={SCREEN} style={{ w: W, h: H }}>
              <ControlLooksWallpaper kind={wallpaper} w={W} h={H} isVeiled={isVeiled} />
              <Across role="none" style={{ abs: [0, clockTop(H), 0, null] }}>
                <LockClock label={time.time} timeID="lock-time" minutes={time.minutes} hasMoves={false} />
              </Across>
              <Across role="none" style={{ abs: [0, clockTop(H) + dayTop(false), 0, null] }}>
                <LockDay date={time.date} isLarge={false} />
              </Across>
              <LockPassword person={person} top={promptTop(H, PROMPT_HEIGHT)} state={state} onSubmit={noop} />
              <LockStatus inset={barInset(16)} battery={{ level: 82, state: "discharging" }} state={state} onChoose={onChoose} />
            </Whole>
          )}
        </Preview>
      </Fakes>
    </BarLook.Provider>
  );
};

/** The top corner alone, in one state. */
const BarCase: FC<BarCaseProps> = props => {
  const { look, wallpaper, stop, count = 1 } = props;
  const people = count === 1 ? undefined : <BarPeople users={usersOf(count)} chosen={0} onChoose={noop} />;

  return (
    <Case role="none">
      {wallpaper === "gold" ? undefined : <ControlLooksWallpaper kind={wallpaper} w={420} h={96} isVeiled />}
      <BarLook.Provider value={{ ...look, people }}>
        <Fakes fakes={fakes(PERSON, stop)}>
          <Preview>
            <LockStatus inset={16} battery={{ level: 82, state: "discharging" }} state={LOCKED} onChoose={noop} />
          </Preview>
        </Fakes>
      </BarLook.Provider>
    </Case>
  );
};

const Live: FC<{ readonly look: BarLookKind }> = props => {
  const { look } = props;
  const k = useKnobs({
    people: knob<number>(1, COUNTS),
    wallpaper: knob<ScreenProps["wallpaper"]>("gold", ["gold", "bright", "busy"]),
    menu: knob<ScreenProps["menu"]>("power", ["none", "wifi", "layout", "power"]),
    signIn: knob<boolean>(false),
    reducedTransparency: knob<boolean>(false),
    veilOverPicture: knob<boolean>(true),
  });

  return <Screen look={look} count={k.people} wallpaper={k.wallpaper} menu={k.menu} isSignIn={k.signIn} isOpaque={k.reducedTransparency} isVeiled={k.veilOverPicture} />;
};

/** The screen with several people, in the look that is picked. Its knobs have names of their own, so that
 *  it opens at three people whatever another entry was left at. */
const Several: FC = () => {
  const k = useKnobs({
    look: knob<string>(LOOKS[2]!.name, LOOKS.map(l => l.name)),
    severalPeople: knob<number>(3, COUNTS),
    wallpaper: knob<ScreenProps["wallpaper"]>("gold", ["gold", "bright", "busy"]),
    menu: knob<ScreenProps["menu"]>("none", ["none", "wifi", "layout", "power"]),
    signIn: knob<boolean>(false),
    reducedTransparency: knob<boolean>(false),
    veilOverPicture: knob<boolean>(true),
  });
  const { kind } = LOOKS.find(l => l.name === k.look)!;

  return <Screen look={kind} count={k.severalPeople} wallpaper={k.wallpaper} menu={k.menu} isSignIn={k.signIn} isOpaque={k.reducedTransparency} isVeiled={k.veilOverPicture} />;
};

/** Every look over every background: at rest, then each state. */
const States: FC<{ readonly wallpaper: ScreenProps["wallpaper"] }> = props => {
  const { wallpaper } = props;

  return (
    <Sheet role="none">
      <Line role="none">
        <Name role="none">{""}</Name>
        {["At rest (and with the pointer over it)", "Power button pressed", "Keyboard focus on it"].map(title => <Head key={title} role="none">{title}</Head>)}
      </Line>
      {LOOKS.map(({ kind, name }) => (
        <Line key={kind} role="none">
          <Name role="none">{name}</Name>
          <BarCase look={{ kind, isOpaque: false }} wallpaper={wallpaper} />
          <BarCase look={{ kind, isOpaque: false, pressed: "lock-power" }} wallpaper={wallpaper} />
          <BarCase look={{ kind, isOpaque: false }} wallpaper={wallpaper} stop="lock-power" />
        </Line>
      ))}
    </Sheet>
  );
};

/** Each look at rest over each background, and as with reduced transparency. */
const AtRest: FC = () => {
  const k = useKnobs({ people: knob<number>(1, COUNTS) });

  return (
    <Sheet role="none">
      <Line role="none">
        <Name role="none">{""}</Name>
        {["Dark background", "Bright picture", "Busy picture", "Reduced transparency, busy"].map(title => <Head key={title} role="none">{title}</Head>)}
      </Line>
      {LOOKS.map(({ kind, name }) => (
        <Line key={kind} role="none">
          <Name role="none">{name}</Name>
          {(["gold", "bright", "busy"] as const).map(wallpaper => <BarCase key={wallpaper} look={{ kind, isOpaque: false }} wallpaper={wallpaper} count={k.people} />)}
          <BarCase look={{ kind, isOpaque: true }} wallpaper="busy" count={k.people} />
        </Line>
      ))}
    </Sheet>
  );
};

//
// Entries.
//

const FULL = { group: GROUP, size: [W, H] as [number, number], padding: 0 };
const SHEET = { group: GROUP, size: [1960, 470] as [number, number], padding: 0 };
const STATES_SHEET = { group: GROUP, size: [1530, 470] as [number, number], padding: 0 };

export const People = entry("Lock controls: several people", () => <Several />, FULL);
export const Rest = entry("Lock controls: four ways side by side", () => <AtRest />, SHEET);
export const Today = entry("Lock controls A: today", () => <Live look="today" />, FULL);
export const Clear = entry("Lock controls B: setup's soft controls", () => <Live look="clear" />, FULL);
export const Smoke = entry("Lock controls C: dark smoke", () => <Live look="smoke" />, FULL);
export const Plain = entry("Lock controls D: softer shape", () => <Live look="plain" />, FULL);
export const StatesDark = entry("Lock controls: states, dark background", () => <States wallpaper="gold" />, STATES_SHEET);
export const StatesBright = entry("Lock controls: states, bright picture", () => <States wallpaper="bright" />, STATES_SHEET);
export const StatesBusy = entry("Lock controls: states, busy picture", () => <States wallpaper="busy" />, STATES_SHEET);
