// The lock screen and sign-in screen prototype (T205), in three candidates put to the owner:
// - A: the clock at the top, the people in a row at the middle, the password field under the chosen
//   one (in the manner of macOS's login window and the consoles' user selection).
// - B: the clock and the date alone first; a key or a press brings the chosen person large, the
//   field under them, and the others small in a row at the bottom (Windows, GNOME, iPadOS).
// - C: the clock and the last person's field at once, the others small under the field: one person
//   first, for a machine one person uses most of the time.
// - D (T232, a trial the owner asked for on T205): one person alone in the middle with the field, as
//   C without the row; every indicator and control in one bar at the top right, the other people as
//   small pictures at its start (otherPeople.tsx); nothing at the bottom.
//
// One field, mounted in every state and kept focused, so the keyboard alone does everything: typing
// goes to the field (on B's clock it brings the field, the key typed in it); Left and Right, while
// the field is empty, choose the person before or after; Return submits; Escape clears the field,
// then goes back (to the clock in B, to the row with nobody chosen in A, to the first person in C
// and D).
// Every person is also a button. A press on it, as any press outside a field, takes the keys from the
// field (the framework's rule today); a press on the field gives them back (kit/design/lock-screen.md). The power
// menu is at the bottom end in every state, so nobody is stuck. Nothing of a session behind the
// screen is shown, only that one is open ("Signed in"). No entrance or exit motion: each state
// appears whole in its first frame.
//
// The check is made up: PASSWORD (users.ts) is accepted after 0.7 s, anything else refused and the
// field emptied; after ATTEMPTS refusals the field closes for 60 s, counted down.
import { useEffect, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, CrossFade, Text } from "@rouge-kit/components";
import {
  barInset, clockTop, dayTop, GoldBackground, LeavingScreen, LockClock, LockDay, LockPerson, PROMPT, promptTop,
  type BackgroundDensity, type GoldLight, type LockLeaving, type TimeLook, type LightMotion,
} from "@rouge-kit/lock-look";
import { LockBackground, type LockBackgroundKind } from "./lockBackground.tsx";
import { UserRow } from "./userRow.tsx";
import { SecretField, type SecretCheck } from "./secretField.tsx";
import { LockControls, type LockMachine } from "./lockControls.tsx";
import { BarPeople } from "./barPeople.tsx";
import { AVATAR, TILE_GAP, TILE_W, rowSize, rowWindow, slotX, type AvatarSize } from "./metrics.ts";
import { ATTEMPTS, PASSWORD, type LockUser } from "./users.ts";
import { LOCK_MINUTES, strings } from "./strings.ts";

//
// Types.
//

export type LockDesign = "a" | "b" | "c" | "d";

/** Where "Signed in" goes in layout D (T310): under the name (the space taken back when nobody's
 *  session is open), or in the line under the field. */
export type SessionPlace = "name" | "field";

//
// Constants.
//

/** The field's width (secretField.tsx). */
const FIELD_W = 248;
const LOCKOUT_S = 60;
const CHECK_MS = 700;

/** "Signed in" under the name, with the gap over it. */
const SESSION_H = 12 + 20;
/** The clock's top on a screen of B, as a share of the height; in A, C and D, `clockTop`. */
const CLOCK_ALONE_TOP = 0.3;

//
// Props.
//

interface LockScreenProps {
  readonly design: LockDesign;
  readonly users: readonly LockUser[];
  readonly w: number;
  readonly h: number;
  readonly background: LockBackgroundKind;
  /** The backgrounds' color; undefined: the chosen person's. */
  readonly color: string | undefined;
  readonly speed: number;
  readonly density: BackgroundDensity;
  readonly isFrozen?: boolean;
  /** With `isFrozen`, the moment the dust or the gold shows, in seconds of its own time. */
  readonly frozenAt?: number;
  /** The screen's corner radius (0: square); the controls keep clear of it. */
  readonly cornerRadius: number;
  readonly isCapsLockOn?: boolean;
  /** The person chosen when it opens. */
  readonly initialChosen: number;
  /** The light bands' glows: a soft shadow each, which costs about four times the rest of the
   *  picture in a software painter (kit/design/lock-screen.md, section 5). */
  readonly hasGlows?: boolean;
  /** The dust's depth of field and brightness (dustBackground.tsx). */
  readonly focus?: number;
  readonly brightness?: number;
  /** The gold's light, what it passes through, and the flakes' shine (goldBackground.tsx). */
  readonly rays?: number;
  readonly light?: GoldLight;
  readonly shine?: number;
  /** How the gold's shafts move, and how fast (goldBackground.tsx; T3116). */
  readonly motion?: LightMotion;
  readonly motionSpeed?: number;
  /** How long the gold takes to change to another person's color, in seconds. */
  readonly colorLength?: number;
  /** How long the background takes to cross into another person's, in milliseconds (T310). */
  readonly fadeLength?: 300 | 600;
  /** How the gold lights the time (goldBackground.tsx). */
  readonly timeLook?: TimeLook;
  /** Over the gold, the time drawn by the scene, lit by it (the default), or drawn as the
   *  interface's own text, its digits rolling and blurring as the animated number draws them (T310). */
  readonly isTimeLit?: boolean;
  /** Opens at rest: B's clock alone, A's row with nobody chosen. */
  readonly isInitiallyAtRest?: boolean;
  readonly initialText?: string;
  readonly initialCheck?: SecretCheck;
  /** Called when the password is accepted; without it, the screen shows that it is unlocked. */
  readonly onUnlock?: () => void;
  /** Locking, the interface begins to come: what the screen covers may leave (LeavingScreen). */
  readonly onArrive?: () => void;
  /** Another person chosen (T310: the canvas shows their wallpaper on the desktop behind). */
  readonly onChoose?: (user: LockUser) => void;
  /** Layout D's bar: a laptop's (battery, Wi-Fi) or a desktop's (wired network). */
  readonly machine?: LockMachine;
  /** The clock's time, in minutes since midnight (10:24 when absent). */
  readonly minutes?: number;
  /** Layout D: where "Signed in" goes (SessionPlace). */
  readonly sessionPlace?: SessionPlace;
  /** Set once signing in: the screen leaves (LockLeaving). */
  readonly leaving?: LockLeaving;
  readonly testID?: string;
}

//
// Style.
//

const Front = tiwi.view`
  absolute
`;

const Whole = tiwi.view`
  relative
`;

const Place = tiwi.view`
  absolute
`;

const Across = tiwi(Column)`
  absolute
  items-center
`;

// B's clock alone: a press anywhere brings the field (a key does too, through the field).
const Curtain = tiwi.view`
  absolute
`;

const Hint = tiwi.text`
  text-sm
  font-medium
  text-white/80
`;

const Done = tiwi(Column)`
  items-center
  gap-4
  px-8
  py-6
  rounded-3xl
  corner-continuous
  bg-material
  border-hairline
  border-line-1
  shadow-floating

  ${{
    frosted: "backdrop-material",
  }}
`;

//
// Component.
//

export const LockScreen: FC<LockScreenProps> = props => {
  const { design, users, w, h, background, color, speed, density, isFrozen, frozenAt, hasGlows, focus, brightness, rays, light, shine, motion, motionSpeed, colorLength, fadeLength = 600, timeLook, isTimeLit = true, cornerRadius, isCapsLockOn, initialChosen, isInitiallyAtRest, initialText, initialCheck, onUnlock, onArrive, onChoose, sessionPlace = "name", minutes = LOCK_MINUTES, machine, leaving, testID = "lock" } = props;
  const [chosen, setChosen] = useState(Math.min(initialChosen, users.length - 1));
  const [isAtRest, setIsAtRest] = useState(!!isInitiallyAtRest);
  const [text, setText] = useState(initialText ?? "");
  const [check, setCheck] = useState<SecretCheck>(initialCheck ?? "idle");
  const [wait, setWait] = useState(LOCKOUT_S);
  const [attempts, setAttempts] = useState(0);
  const [isUnlocked, setIsUnlocked] = useState(false);
  const [hasChosen, setHasChosen] = useState(false);
  const user = users[chosen]!;

  // The made-up check, and the count-down after too many refusals. Started by a submit only, so a
  // case that opens "checking" or "locked" stays as it is. The field keeps its dots until the answer
  // is there (T310). Refused, it is emptied. Accepted, the password is dropped and as many dots
  // stand in for it while the screen leaves.
  const [submitted, setSubmitted] = useState("");
  useEffect(() => {
    if (submitted === "") {
      return;
    }
    const t = setTimeout(() => {
      if (submitted === PASSWORD) {
        if (onUnlock) {
          onUnlock();
          setText(t => "•".repeat(t.length));
        } else {
          setIsUnlocked(true);
          setText("");
        }
        setCheck("idle");
        setAttempts(0);
      } else {
        setCheck(attempts + 1 >= ATTEMPTS ? "locked" : "refused");
        setAttempts(a => a + 1);
        setWait(LOCKOUT_S);
        setText("");
      }
      setSubmitted("");
    }, CHECK_MS);
    return () => clearTimeout(t);
  }, [submitted]);
  const isCounting = check === "locked" && attempts >= ATTEMPTS;
  useEffect(() => {
    if (!isCounting) {
      return;
    }
    const t = setInterval(() => setWait(s => {
      if (s <= 1) {
        setCheck("idle");
        setAttempts(0);
        return LOCKOUT_S;
      }
      return s - 1;
    }), 1000);
    return () => clearInterval(t);
  }, [isCounting]);

  const choose = (i: number) => {
    const next = Math.min(Math.max(0, i), users.length - 1);
    setChosen(next);
    onChoose?.(users[next]!);
    setHasChosen(true);
    setText("");
    setCheck(c => (c === "locked" ? c : "idle"));
    setIsAtRest(false);
  };
  const change = (t: string) => {
    setText(t);
    setIsAtRest(false);
    setCheck(c => (c === "refused" ? "idle" : c));
  };
  const submit = () => {
    if (isAtRest) {
      setIsAtRest(false);
      return;
    }
    if (text === "" || check === "checking" || check === "locked") {
      return;
    }
    setCheck("checking");
    setSubmitted(text);
  };
  const cancel = () => {
    if (check === "checking") {
      return;
    }
    if (text !== "") {
      setText("");
      return;
    }
    if (design === "c" || design === "d") {
      choose(0);
      return;
    }
    setIsAtRest(true);
  };
  const lockAgain = () => {
    setIsUnlocked(false);
    setIsAtRest(!!isInitiallyAtRest);
  };

  // Where things are. A: the row at 40% of the height, the field under the chosen tile. B and C:
  // the chosen person large and the field under them, the others in a small row lower down.
  const inset = barInset(cornerRadius);
  const isRow = design === "a";
  const rowAvatar: AvatarSize = isRow ? rowSize(users.length, w) : "tiny";
  const cap = Math.floor((w - 192 + TILE_GAP) / (TILE_W[rowAvatar] + TILE_GAP));
  const win = rowWindow(users.length, chosen, cap);
  const slot = (chosen - win.start) + (win.before > 0 ? 1 : 0);
  const rowTop = isRow ? Math.round(h * 0.4) : design === "b" ? Math.round(h * 0.8) : Math.round(h * 0.74);
  const bigAvatar: AvatarSize = design === "b" ? "huge" : "large";
  // D: the person and the field at the bottom of the screen (T1618); "Signed in" under the name
  // takes its space only when it is shown, or sits in the line under the field.
  const isOneBar = design === "d";
  const isSessionUnderName = !isOneBar || sessionPlace === "name";
  const personH = PROMPT.person + (isSessionUnderName && (user.isSignedIn || !isOneBar) ? SESSION_H : 0);
  const bigTop = design === "b" ? Math.round(h * 0.24) : isOneBar ? promptTop(h, personH + PROMPT.gap + PROMPT.field + PROMPT.message) : Math.round(h * 0.36);
  const fieldTop = isRow ? rowTop + AVATAR[rowAvatar].d + 8 + 16 + 64 : bigTop + personH + PROMPT.gap;
  const fieldLeft = isRow
    ? Math.min(Math.max(inset, slotX(slot, win.slots, rowAvatar, w) + TILE_W[rowAvatar] / 2 - FIELD_W / 2), w - inset - FIELD_W)
    : (w - FIELD_W) / 2;
  const showsClock = !(design === "b" && !isAtRest);
  const showsPerson = !isRow && !(design === "b" && isAtRest);
  const showsRow = isRow || (showsPerson && users.length > 1 && !isOneBar);
  const isFieldHidden = isAtRest || isUnlocked;
  // The gold is drawn around the clock's time: its far part under it, its near part and the time
  // itself, lit by the scene, over it.
  const isGold = background === "gold";
  const isTimeInScene = isGold && isTimeLit;
  // The time over a wallpaper is another element than the one the gold draws: while the two cross,
  // the scene leaves out only its own.
  const timeID = isTimeInScene ? `${testID}-time` : `${testID}-time-plain`;
  const sceneColor = color ?? user.color;
  const isLarge = design === "b";
  const timeTop = isLarge ? Math.round(h * CLOCK_ALONE_TOP) : clockTop(h);
  const day = showsClock ? <Across role="none" style={{ abs: [0, timeTop + dayTop(isLarge), 0, null] }}><LockDay date={strings.date} isLarge={isLarge} /></Across> : null;

  return (
    <LeavingScreen w={w} h={h} testID={testID} label={strings.lockScreen} leaving={leaving} isTimeInScene={isTimeInScene} onArrive={onArrive}>
      {scene => ({
        background: <LockBackground kind={background} person={user} w={w} h={h} color={sceneColor} speed={speed} density={density} isFrozen={isFrozen} time={frozenAt} isLean={!hasGlows} focus={focus} brightness={brightness} rays={rays} light={light} shine={shine} motion={motion} motionSpeed={motionSpeed} shapeOf={isTimeInScene ? timeID : undefined} isEntering={scene.isEntering} enterAt={scene.enterAt} enterLength={scene.enterLength} travel={scene.travel} isReversed={scene.isReversed} curve={scene.curve} streak={scene.streak} lensFade={scene.lensFade} cornerRadius={cornerRadius} colorLength={colorLength} fadeLength={fadeLength} />,
        clock: showsClock ? (
          <>
            <Across role="none" style={{ abs: [0, timeTop, 0, null] }}>
              <LockClock label={`${strings.time(minutes)}, ${strings.date}`} timeID={timeID} fadeLength={fadeLength} minutes={minutes} hasMoves isLarge={isLarge} />
            </Across>
            {scene.isAtHome ? day : null}
          </>
        ) : undefined,
        // The gold's part over the time, and the time itself, cross with the background (T310).
        front: (
          <Front role="none" style={{ w, h }}>
            <CrossFade contentKey={isTimeInScene && showsClock ? "gold" : "none"} duration={fadeLength} blurFade={12} resize="instant">
              <Whole role="none" style={{ w, h }}>
                {isTimeInScene && showsClock ? <GoldBackground w={w} h={h} color={sceneColor} speed={speed} density={density} isFrozen={isFrozen} time={frozenAt} focus={focus} brightness={brightness} rays={rays} light={light} shine={shine} motion={motion} motionSpeed={motionSpeed} colorLength={colorLength} timeLook={timeLook} shapeOf={timeID} layer="front" isEntering={scene.isEntering} enterAt={scene.enterAt} enterLength={scene.enterLength} travel={scene.travel} isReversed={scene.isReversed} curve={scene.curve} streak={scene.streak} lensFade={scene.lensFade} cornerRadius={cornerRadius} timeBlur={scene.blur} /> : null}
              </Whole>
            </CrossFade>
          </Front>
        ),
        content: (
          <>
            {scene.isAtHome ? null : day}
            {design === "b" && isAtRest ? (
              <>
                <Curtain role="button" aria-label={strings.pressAnyKey} focusable={false} testID="lock-curtain" style={{ abs: [0, 0], w, h }} onPress={() => setIsAtRest(false)} />
                <Across role="none" style={{ abs: [0, Math.round(h * 0.86), 0, null] }}>
                  <Hint role="none">{strings.pressAnyKey}</Hint>
                </Across>
              </>
            ) : null}
            {showsPerson && !isUnlocked ? (
              <Across role="none" style={{ abs: [0, bigTop, 0, null] }}>
                {/* When another person is chosen, the picture and the name cross with a blur fade (T310). */}
                <CrossFade contentKey={user.id} duration={300} testID="lock-person">
                  <LockPerson name={user.name} color={user.color} size={AVATAR[bigAvatar]} note={isSessionUnderName && user.isSignedIn ? strings.signedIn : undefined} />
                </CrossFade>
              </Across>
            ) : null}
            {showsRow && !isUnlocked ? (
              <Place role="none" style={{ abs: [slotX(0, win.slots, rowAvatar, w), rowTop] }}>
                <UserRow users={users} chosen={isRow && isAtRest ? undefined : chosen} size={rowAvatar} window={win} onChoose={choose} />
              </Place>
            ) : null}
            {isUnlocked ? (
              <Across role="none" style={{ abs: [0, Math.round(h * 0.4), 0, null] }}>
                <Done $frosted={scene.isAtHome} role="status" aria-label={strings.unlocked(user.name)} testID="lock-unlocked">
                  <Text role="none" $size="lg" $weight="semibold">{strings.unlocked(user.name)}</Text>
                  <Button testID="lock-again" onPress={lockAgain}>{strings.lockAgain}</Button>
                </Done>
              </Across>
            ) : (
              <Place key={check === "locked" ? "closed" : "open"} role="none" style={{ abs: [fieldLeft, fieldTop] }}>
                <SecretField
                  name={user.name}
                  value={text}
                  check={check}
                  wait={wait}
                  isCapsLockOn={isCapsLockOn}
                  note={!isSessionUnderName && user.isSignedIn ? strings.signedIn : undefined}
                  isNoteFading={hasChosen}
                  isHidden={isFieldHidden}
                  onChange={change}
                  onSubmit={submit}
                  onCancel={cancel}
                  onArrow={k => (isAtRest && design === "b" ? setIsAtRest(false) : choose(chosen + (k === "ArrowLeft" ? -1 : 1)))}
                />
              </Place>
            )}
            <LockControls inset={inset} isOneBar={isOneBar} machine={machine}>
              {isOneBar && !isUnlocked ? <BarPeople users={users} chosen={chosen} onChoose={choose} /> : null}
            </LockControls>
          </>
        ),
      })}
    </LeavingScreen>
  );
};
