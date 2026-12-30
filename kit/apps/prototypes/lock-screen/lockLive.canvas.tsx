// The lock screen live, with the field and the bar in the one glass and the gold drawing the time as the lock
// screen does (T2743, from T2742; the owner, 2026-12-30: "B clear glass
// is nice, but let's see an interactive version so that I can see focus/not states."). Click into the field
// and out of it, Tab to it and away, type, and send with Return or the button. "open" passes; anything else
// is refused. The entry's controls choose the glass, the picture behind, the line under the field, the yellow
// ring, and the closed state. The pictures but the gold are drawn for this.
import type { FC } from "react";
import { entry, isSnapshot, knob, useKnobs } from "@rouge-kit/canvas";
import { Column, Preview } from "@rouge-kit/components";
import { batteryMedium, power, wifi } from "@rouge-kit/icons";
import { barInset, clockTop, dayTop, GlassLook, GoldBackground, LockBar, LockClock, LockDay, LockInk, LockPerson, PROMPT, promptTop, TIME_LOOK, type GlassVersion, type LockBarItem } from "@rouge-kit/lock-look";
import { tiwi } from "@rouge-kit/style";
import { LockLiveField, PASSES, type LiveHint } from "./lockLiveField.tsx";
import { LockLivePicture } from "./lockLivePicture.tsx";
import { inkOver } from "./lockOneLookScreen.tsx";
import { PICTURE_NAMES, pictureNamed } from "./lockPictureNames.ts";
import { LOCK_MINUTES, strings } from "./strings.ts";

//
// Constants.
//

/** Narrow enough to be whole beside the thread in a preview. */
const W = 1030;
const H = 680;
const TOP = promptTop(H, PROMPT.person + PROMPT.gap + PROMPT.field + PROMPT.message);
const AVATAR = { d: 96, text: 36, line: 44 } as const;
const HINTS: Readonly<Record<string, LiveHint>> = { "Nothing": "none", "Caps Lock is on": "capsLock", "How to start typing": "howToType" };
/** The person's color, which the gold is drawn in too. */
const COLOR = "#3b82c4";
const GLASS: Readonly<Record<string, GlassVersion>> = { "Clear (lighter)": "clear", "Dense (darker)": "dense" };
const noop = () => undefined;
const BAR: readonly LockBarItem[] = [
  { kind: "status", testID: "battery", label: strings.battery, icon: batteryMedium, text: "82%" },
  { kind: "menu", testID: "wifi", label: strings.wifi, trigger: wifi, entries: [{ value: "harbor", label: "Harbor" }], onAction: noop },
  { kind: "menu", testID: "power", label: strings.power, trigger: power, entries: [{ value: "restart", label: "Restart" }], onAction: noop },
];

//
// Style.
//

const Screen = tiwi.view`
  relative
  overflow-hidden
`;

// What a click beside the field lands on: it takes the focus from the field and draws nothing for it.
const Away = tiwi.view`
  absolute
  inset-0
  outline-none
`;

const Across = tiwi(Column)`
  absolute
  items-center
`;

const How = tiwi.text`
  text-xs
  text-white
`;

const Chip = tiwi.view`
  absolute
  px-3
  py-1
  rounded-full
  bg-black/60
`;

//
// Component.
//

const Live: FC = () => {
  const k = useKnobs({
    "Glass version": knob<string>("Clear (lighter)", Object.keys(GLASS)),
    "Picture": knob<string>(PICTURE_NAMES.gold, Object.values(PICTURE_NAMES)),
    "Line under the field": knob<string>("Nothing", Object.keys(HINTS)),
    "Yellow ring when focused": knob<boolean>(false),
    "Too many tries (field off)": knob<boolean>(false),
    "Dim the picture by 30%": knob<boolean>(true),
  });
  const picture = pictureNamed(k["Picture"]);
  const version = GLASS[k["Glass version"]]!;
  // The gold as the lock screen draws it (lockGold.tsx): behind the time, and before it the layer that draws it.
  const gold = (part: "behind" | "front") => (
    <GoldBackground w={W} h={H} color={COLOR} speed={1} density="medium" isFrozen={isSnapshot()} cornerRadius={16} veil={part === "behind" && k["Dim the picture by 30%"] ? 0.3 : undefined} shapeOf="live-time" layer={part} timeLook={part === "front" ? TIME_LOOK : undefined} />
  );

  // `abs`: start, top, end, bottom.
  return (
    <LockInk.Provider value={inkOver(picture, "together", false, false)}>
      <Screen role="none" style={{ w: W, h: H }}>
        {picture === "gold" ? gold("behind") : <LockLivePicture picture={picture} w={W} h={H} isVeiled={k["Dim the picture by 30%"]} />}
        <Away role="none" takesPointer focusable={false} onPress={noop} />
        <Across role="none" style={{ abs: [0, clockTop(H), 0, null] }}>
          <LockClock label={strings.clock} timeID="live-time" minutes={LOCK_MINUTES} hasMoves={false} />
        </Across>
        <Across role="none" style={{ abs: [0, clockTop(H) + dayTop(false), 0, null] }}>
          <LockDay date="Tuesday, March 3" isLarge={false} />
        </Across>
        {picture === "gold" ? gold("front") : undefined}
        <Across role="none" style={{ abs: [0, TOP, 0, null] }}>
          <Preview>
            <LockPerson name="Ada Brennan" color={COLOR} size={AVATAR} />
          </Preview>
        </Across>
        <Across role="none" style={{ abs: [0, TOP + PROMPT.person + PROMPT.gap, 0, null] }}>
          <LockLiveField version={version} hint={HINTS[k["Line under the field"]]!} hasRing={k["Yellow ring when focused"]} isClosed={k["Too many tries (field off)"]} />
        </Across>
        <GlassLook.Provider value={{ version, isOpaque: false, isStrong: false }}>
          <LockBar label={strings.controls} testID="live-bar" inset={barInset(16)} items={BAR} />
        </GlassLook.Provider>
        <Chip role="none" style={{ abs: [16, null, null, 16] }}>
          <How>{`“${PASSES}” passes, anything else is refused. Click beside the field, or Tab, to leave it.`}</How>
        </Chip>
      </Screen>
    </LockInk.Provider>
  );
};

//
// Entries.
//

export const LiveField = entry("Lock screen: live", () => <Live />, { group: "Prototypes/Lock screen: one look (T2743)", size: [W, H], padding: 0 });
