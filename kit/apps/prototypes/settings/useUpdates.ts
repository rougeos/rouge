// What Maintenance knows of the system's updates (T3233): the controller behind the page's states
// (kit/docs/app-structure.md). Everything here is made up; canvas entries fake it for each state.
// The names are the page's own.
import { controller } from "@rouge-kit/react";

//
// Types.
//

/** Why the last try did not get there. */
export type Ending =
  | "stopped" | "turnedOff" | "noConnection" | "noRoom" | "notVerified"
  | "oldSignature" | "earlierMissing" | "justStarted" | "unknown";

export type UpdatePhase =
  /** Nothing newer is known. `checkedAt` is undefined before the first look. */
  | { readonly kind: "idle"; readonly checkedAt: Date | undefined }
  | { readonly kind: "checking" }
  | { readonly kind: "available"; readonly missingBytes: number | undefined }
  | { readonly kind: "downloading"; readonly doneBytes: number | undefined }
  /** Downloaded and being written: it cannot be stopped. */
  | { readonly kind: "preparing" }
  | { readonly kind: "ready" }
  | { readonly kind: "ended"; readonly task: "check" | "download"; readonly ending: Ending; readonly missingBytes: number | undefined }
  /** The newest version is not installed by itself any more. */
  | { readonly kind: "setAside"; readonly because: "wentBack" | "didNotStart" }
  /** The version before starts at the next restart. */
  | { readonly kind: "goingBack" }
  /** The updater cannot say what is installed. */
  | { readonly kind: "broken" };

export interface UpdatesController {
  readonly version: string;
  readonly previousVersion: string;
  readonly newVersion: string;
  readonly newDate: Date;
  /** The most that is downloaded. */
  readonly totalBytes: number;
  readonly phase: UpdatePhase;
  readonly onCheck: () => void;
  readonly onDownload: () => void;
  readonly onStop: () => void;
  readonly onRestart: () => void;
  readonly onGoBack: () => void;
  readonly onStay: () => void;
  readonly onInstallAgain: () => void;
}

//
// Constants.
//

const nothing = () => {};

/** The made-up computer (exported for the fakes that change its state). */
export const UPDATES: UpdatesController = {
  version: "1.4",
  previousVersion: "1.3",
  newVersion: "1.5",
  newDate: new Date(2026, 11, 28),
  totalBytes: 2_100_000_000,
  phase: { kind: "idle", checkedAt: new Date(2027, 0, 2, 9, 12) },
  onCheck: nothing,
  onDownload: nothing,
  onStop: nothing,
  onRestart: nothing,
  onGoBack: nothing,
  onStay: nothing,
  onInstallAgain: nothing,
};

export const useUpdates = controller(function useUpdates(): UpdatesController {
  return UPDATES;
});
