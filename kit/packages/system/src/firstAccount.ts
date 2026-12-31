// The first account of a new computer, for the setup program and nothing else (T1817): an entry of its
// own, `@rouge-kit/system/first-account`, so that no other app comes across it. What refuses another
// program is the service's socket, which answers the user `rouge-setup` only. Its stand-in is
// `@rouge-kit/system/first-account/testing`.
import { useSyncExternalStore } from "react";
import { connectTo, firstAccountOver, keyMarkIn, type FirstAccount } from "./firstAccountOperation.ts";

export type { AccountPlace, FirstAccount, FirstAccountAnswers, FirstAccountPrivacy, FirstAccountRefusal, NotMade, SignInStep } from "./firstAccountOperation.ts";

/** The setup's own folder (os/docs/setup.md), kept over a start again. Only its unit names one. */
const folder = process.env.ROUGE_SETUP_PROGRESS;

const operation = firstAccountOver(connectTo("/run/rouge/first-account"), {
  note: (line) => console.warn(`[system] first account: ${line}`),
  keyMark: folder ? keyMarkIn(folder) : undefined,
});

/** The one operation of this program: it belongs to no page, and goes on when a page goes away. The
 *  setup reads it in a controller of its own, which a canvas entry fakes (docs/app-structure.md). */
export function useFirstAccount(): FirstAccount {
  return useSyncExternalStore(operation.subscribe, operation.current);
}
