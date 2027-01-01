// What the question when memory runs out shows, from what the compositor's feed says is paused: the
// units of one app are one row, and an app's name and icon come from what is installed, never from
// the unit.
import { t, type Text } from "@rouge-kit/intl";
import type { PausedMemory, PausedUnit } from "@rouge-kit/shell-feed";
import type { AppIconFile, AppNames } from "@rouge-kit/system";
import { asker } from "@rouge-kit/open-with/plain-text";

//
// Types.
//

export interface PausedApp {
  readonly id: string;
  readonly name: Text;
  /** Undefined for one with no icon. */
  readonly icon: AppIconFile | undefined;
  readonly isEnvironment: boolean;
  readonly windowCount: number;
  readonly bytes: number;
  /** It was told to end, and is not gone yet. */
  readonly isEnding: boolean;
  /** What an order to end it names. */
  readonly unitIds: readonly string[];
}

/** `asking`: nothing was ended yet. Then, once what was ended is gone: `notEnough`, or `roomAgain`. */
export type MemoryStage = "asking" | "notEnough" | "roomAgain";

export interface MemoryQuestionView {
  /** The person's own, the largest first. */
  readonly apps: readonly PausedApp[];
  /** What the apps of other people hold together; 0 where they have none. */
  readonly otherBytes: number;
  readonly stage: MemoryStage;
}

/** What was told since the question came up. */
export interface MemoryTold {
  readonly paused: PausedMemory | undefined;
  /** Something that was told to end is gone. */
  readonly hasEnded: boolean;
  /** The last order was not taken. */
  readonly isFailed: boolean;
}

//
// Constants.
//

export const NOTHING_TOLD: MemoryTold = { paused: undefined, hasEnded: false, isFailed: false };

//
// Functions.
//

/** What is known once the feed tells of `paused`. An app can be ending for a while and then not end: the
 *  order was refused late, which is told before the list says that the app is no longer ending. */
export function memoryTold(told: MemoryTold, paused: PausedMemory | undefined): MemoryTold {
  if (!paused) {
    return NOTHING_TOLD;
  }
  const before = told.paused?.units ?? [];
  const isEndingIn = (units: readonly PausedUnit[], id: string) => units.some(unit => unit.id === id && unit.isEnding);
  const isGone = before.some(({ id, isEnding }) => isEnding && !paused.units.some(unit => unit.id === id));
  const isNewOrder = paused.units.some(({ id, isEnding }) => isEnding && !isEndingIn(before, id));
  return { paused, hasEnded: told.hasEnded || isGone, isFailed: told.isFailed && !isNewOrder && isSameList(told.paused, paused) };
}

/** Whether nothing went, came or changed but what is ending, and the number that each press counts up. */
function isSameList(one: PausedMemory | undefined, other: PausedMemory): boolean {
  const list = (paused: PausedMemory | undefined) => JSON.stringify({ ...paused, number: undefined, units: paused?.units.map(unit => ({ ...unit, isEnding: undefined })) });
  return list(one) === list(other);
}

/** The question for what is paused now. `hasEnded`: something that was told to end is gone. */
export function memoryQuestionView(paused: PausedMemory, hasEnded: boolean, installed: AppNames | undefined): MemoryQuestionView {
  const groups = new Map<string, PausedUnit[]>();
  for (const unit of paused.units) {
    const key = unit.app === undefined ? `unit ${unit.id}` : `app ${unit.app}`;
    groups.set(key, [...(groups.get(key) ?? []), unit]);
  }
  const apps = [...groups].map(([id, units]) => pausedApp(id, units, installed)).sort((a, b) => b.bytes - a.bytes);
  const isWaiting = !hasEnded || paused.units.some(unit => unit.isEnding);
  return { apps, otherBytes: paused.otherBytes, stage: isWaiting ? "asking" : paused.isEnough ? "roomAgain" : "notEnough" };
}

function pausedApp(id: string, units: readonly PausedUnit[], installed: AppNames | undefined): PausedApp {
  const [{ app, isContainer }] = units;
  const unnamed = isContainer ? t`Development Environment` : t`Background Task`;
  return {
    id,
    name: app === undefined ? unnamed : asker(installed?.names.get(app), app).name,
    icon: app === undefined ? undefined : installed?.icons.get(app),
    isEnvironment: app === undefined && isContainer,
    windowCount: units.reduce((sum, unit) => sum + unit.windowCount, 0),
    bytes: units.reduce((sum, unit) => sum + unit.bytes, 0),
    isEnding: units.every(unit => unit.isEnding),
    unitIds: units.map(unit => unit.id),
  };
}
