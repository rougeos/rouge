// What the question when memory runs out shows, from what the compositor's feed says is paused: the
// units of one app are one row, and an app's name and icon come from what is installed, never from
// the unit.
import { t, type Text } from "@rouge-kit/intl";
import type { PausedMemory, PausedUnit } from "@rouge-kit/shell-feed";
import type { AppIconFile, AppNames } from "@rouge-kit/system";
import { plain } from "./plainText.ts";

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

//
// Functions.
//

/** The question for what is paused now. `hasEnded`: something was told to end since it came up. */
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
    name: app === undefined ? unnamed : plain(installed?.names.get(app) ?? app),
    icon: app === undefined ? undefined : installed?.icons.get(app),
    isEnvironment: app === undefined && isContainer,
    windowCount: units.reduce((sum, unit) => sum + unit.windowCount, 0),
    bytes: units.reduce((sum, unit) => sum + unit.bytes, 0),
    isEnding: units.every(unit => unit.isEnding),
    unitIds: units.map(unit => unit.id),
  };
}
