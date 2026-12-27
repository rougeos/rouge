// The question before a session ends or the computer sleeps, what the end waits for, and the cover
// once it has begun (T2200, T933). For the design round: it offers nothing yet, and the canvas
// stands in for it. Every name and text here is another's words: plain text, and in no log.
import { controller } from "@rouge-kit/react";
import type { AppIconFile } from "@rouge-kit/system";
import type { SessionEnd } from "./useSystemMenu.ts";

//
// Types.
//

/** An app of this person that has work under way, or that has to be waited for. */
export interface UnfinishedWork {
  readonly id: string;
  readonly name: string;
  readonly icon: AppIconFile | undefined;
  /** What it says it is doing. */
  readonly summaries: readonly string[];
  /** It has stopped answering, so it cannot hold the session. */
  readonly isNotResponding?: boolean;
}

export type SessionQuestion =
  | { readonly kind: "unfinished"; readonly end: SessionEnd; readonly apps: readonly UnfinishedWork[]; readonly hasOthers: boolean }
  | { readonly kind: "signedIn"; readonly end: SessionEnd; readonly people: readonly string[]; readonly more: number; readonly administrators: readonly string[] }
  | { readonly kind: "held"; readonly end: SessionEnd; readonly lines: readonly { readonly who: string; readonly why: string }[] }
  | { readonly kind: "failed"; readonly end: SessionEnd }
  | { readonly kind: "sleepRefused"; readonly apps: readonly string[] };

export interface SessionWaiting {
  readonly end: SessionEnd;
  /** The app waited for. */
  readonly appName: string;
}

export interface SessionEndController {
  /** The question on the screen, if one is. */
  readonly question: SessionQuestion | undefined;
  /** What an end that was chosen waits for. */
  readonly waiting: SessionWaiting | undefined;
  /** The end that has begun: the screen is covered. */
  readonly begun: SessionEnd | undefined;
  /** The question's default button: wait, restart with a password, or try again. */
  readonly confirm: () => void;
  readonly cancel: () => void;
  /** Ends now, whatever is unfinished. */
  readonly endAnyway: () => void;
}

//
// Controller.
//

export const useSessionEnd = controller(function useSessionEnd(): SessionEndController {
  return { question: undefined, waiting: undefined, begun: undefined, confirm: () => undefined, cancel: () => undefined, endAnyway: () => undefined };
});
