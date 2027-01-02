// The locked screen over each background to pick from (T3174), today's gold first: the program's own
// screen over fakes of what it reads. Every value is made up.
import type { FC } from "react";
import { entry, isSnapshot, knob, runNow, useKnobs } from "@rouge-kit/canvas";
import { Preview } from "@rouge-kit/components";
import { fake, Fakes } from "@rouge-kit/react";
import { useRecording } from "@rouge-kit/shell-menubar/useRecording";
import type { LockLayouts, LockState } from "./lockLine.ts";
import { LockScreen } from "./lockScreen.tsx";
import { lockTimeAt } from "./lockTimeAt.ts";
import { useBattery } from "./useBattery.ts";
import { useFieldHint } from "./useFieldHint.ts";
import { useLayoutNames } from "./useLayoutNames.ts";
import { useLevel } from "./useLevel.ts";
import { useLockMove } from "./useLockMove.ts";
import { useLockTime } from "./useLockTime.ts";
import { useNetwork } from "./useNetwork.ts";
import { useNow } from "./useNow.ts";
import { usePerson } from "./usePerson.ts";
import { useSceneMotion } from "./useSceneMotion.ts";
import { useSlowCheck } from "./useSlowCheck.ts";
import { useWait } from "./useWait.ts";

//
// Constants.
//

const W = 1440;
const H = 900;

/** What each is called, and its scene's name; the gold is the screen's own. */
const BACKGROUNDS = {
  "Gold": undefined,
  "Aurora": "aurora",
  "Mesh Gradient": "mesh-gradient",
  "Grain Gradient": "grain-gradient",
  "Smoke Ring": "smoke-ring",
  "Cloudsea": "cloudsea",
  "Dunes": "dunes",
  "Windowlight": "windowlight",
  "Fluted": "fluted",
} as const;

type Background = keyof typeof BACKGROUNDS;

const NAMES = Object.keys(BACKGROUNDS) as Background[];

const LOCKED: LockState = {
  number: 1, stage: "locked", isResting: false, hasMoves: true, isArriving: false, screens: ["eDP-1"], typed: 0, typings: 0, isCapsLockOn: false, layout: "English (US)", layouts: undefined, check: "ready", until: undefined, passwordSet: undefined,
  leave: undefined, join: undefined, signIn: undefined, between: undefined, question: undefined, readerTurn: undefined,
};

const NOW = runNow(new Date(2026, 2, 3, 10, 24));

const noop = () => undefined;

// The person's color is the gold's own, so that today's background is seen as it is named.
const ADA = { user: "ada", name: "Ada Brennan", color: "#dbab61", isNameShared: false, isSignedIn: true, isSigningOut: false, hasUnsaved: false, isFromEarlierVersion: false };

const FAKES = [
  fake(usePerson, () => ({ person: ADA, hasOtherAccount: true })),
  fake(useRecording, () => ({ state: "quiet" as const, recorders: [], spoken: undefined })),
  fake(useBattery, () => ({ battery: { level: 82, state: "discharging" as const } })),
  fake(useNetwork, () => ({ connection: { kind: "wifi" as const, bars: 3 as const } })),
  fake(useLockTime, (isShown: boolean) => (isShown ? lockTimeAt(NOW) : undefined)),
  fake(useNow, () => ({ now: NOW })),
  fake(useLayoutNames, (layouts: LockLayouts | undefined) => ({ names: layouts?.names ?? [] })),
  fake(useSceneMotion, () => ({ isMoving: !isSnapshot() })),
  fake(useLockMove, () => ({ leaving: undefined })),
  fake(useLevel, () => ({ change: undefined, isShown: false })),
  fake(useWait, (until: number | undefined) => ({ left: until, isUnknown: false })),
  fake(useSlowCheck, () => ({ isSlow: false })),
  fake(useFieldHint, (isWithout: boolean) => ({ isShown: isWithout })),
];

//
// Props.
//

interface ScreenProps {
  readonly background: Background;
}

//
// Component.
//

const Screen: FC<ScreenProps> = props => {
  const { background } = props;

  return (
    <Fakes fakes={FAKES}>
      <Preview>
        <LockScreen key={background} w={W} h={H} state={LOCKED} isMain backdrop={BACKGROUNDS[background]} onSubmit={noop} onChoose={noop} />
      </Preview>
    </Fakes>
  );
};

const Pick: FC = () => {
  const { background } = useKnobs({ background: knob<Background>("Gold", NAMES) });

  return <Screen background={background} />;
};

//
// Entries.
//

const OPTIONS = { group: "Desktop/Lock Screen Backgrounds", size: [W, H] as [number, number], padding: 0 };

export const Gallery = entry("Lock screen backgrounds", () => <Pick />, OPTIONS);
export const Aurora = entry("Background: Aurora", () => <Screen background="Aurora" />, OPTIONS);
export const MeshGradient = entry("Background: Mesh Gradient", () => <Screen background="Mesh Gradient" />, OPTIONS);
export const GrainGradient = entry("Background: Grain Gradient", () => <Screen background="Grain Gradient" />, OPTIONS);
export const SmokeRing = entry("Background: Smoke Ring", () => <Screen background="Smoke Ring" />, OPTIONS);
export const Cloudsea = entry("Background: Cloudsea", () => <Screen background="Cloudsea" />, OPTIONS);
export const Dunes = entry("Background: Dunes", () => <Screen background="Dunes" />, OPTIONS);
export const Windowlight = entry("Background: Windowlight", () => <Screen background="Windowlight" />, OPTIONS);
export const Fluted = entry("Background: Fluted", () => <Screen background="Fluted" />, OPTIONS);
