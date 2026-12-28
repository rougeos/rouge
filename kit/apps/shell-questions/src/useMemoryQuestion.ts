// The controller of the question when memory runs out (kit/docs/app-structure.md). The compositor's
// feed says what is paused, and it alone judges a press: one that began before the question was
// there does nothing. So nothing here guesses: a row says that it ends once the feed says so.
import { useEffect, useState } from "react";
import { controller } from "@rouge-kit/react";
import { onMemoryOrderRefused, orderOfMemory, sayMemoryDrawn, watchPausedMemory, type PausedMemory } from "@rouge-kit/shell-feed";
import { apps, useSystemValue } from "@rouge-kit/system";
import { memoryQuestionView, type MemoryQuestionView, type PausedApp } from "./pausedApps.ts";

//
// Types.
//

export interface MemoryQuestionController {
  /** Undefined while nothing is paused, and behind the lock. */
  readonly question: MemoryQuestionView | undefined;
  /** The last order was not taken; the question stands. */
  readonly isFailed: boolean;
  /** What the compositor waits to hear is drawn; undefined where it does not ask. */
  readonly drawing: number | undefined;
  readonly drawn: (drawing: number) => void;
  readonly end: (app: PausedApp) => void;
  readonly resume: () => void;
}

interface Told {
  readonly paused: PausedMemory | undefined;
  /** Something was told to end since this question came up. */
  readonly hasEnded: boolean;
  readonly isFailed: boolean;
}

//
// Constants.
//

const NOTHING: Told = { paused: undefined, hasEnded: false, isFailed: false };

//
// Controller.
//

export const useMemoryQuestion = controller(function useMemoryQuestion(): MemoryQuestionController {
  const [{ paused, hasEnded, isFailed }, setTold] = useState(NOTHING);
  const installed = useSystemValue(apps.names);

  useEffect(() => {
    const tell = (next: PausedMemory | undefined) =>
      setTold(told => next ? { paused: next, hasEnded: told.hasEnded || next.units.some(unit => unit.isEnding), isFailed: told.isFailed && isSameButNumber(told.paused, next) } : NOTHING);
    const watch = watchPausedMemory(tell);
    tell(watch.now);
    const stopHearing = onMemoryOrderRefused(() => setTold(told => ({ ...told, isFailed: told.paused !== undefined })));
    return () => {
      watch.stop();
      stopHearing();
    };
  }, []);

  const question = paused && memoryQuestionView(paused, hasEnded, installed.kind === "value" ? installed.value : undefined);
  const end = (app: PausedApp) => void orderOfMemory({ end: app.unitIds });
  const resume = () => void orderOfMemory("goOn");

  return { question, isFailed, drawing: paused?.number, drawn: sayMemoryDrawn, end, resume };
});

//
// Functions.
//

/** A press alone counts the number up: what was said of the last order still stands. */
function isSameButNumber(one: PausedMemory | undefined, other: PausedMemory): boolean {
  return JSON.stringify({ ...one, number: undefined }) === JSON.stringify({ ...other, number: undefined });
}
