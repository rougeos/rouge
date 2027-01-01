// What one app may use of the person's folders (T2891): what its installed build asks for, and what
// the person answered. The real one reads Apps.Access and saves through the permission service; the
// prototype keeps the choice in memory, from the sample apps. The canvas's round fakes it, so that
// the first-start dialog and the page share one answer.
import { useState } from "react";
import { controller } from "@rouge-kit/react";
import type { AskedFolder } from "@rouge-kit/system";
import { SAMPLE_ASKS } from "./folderSamples.ts";

/** `all`: an older yes to all folders. `asked`: what the app asks for. */
export type FolderChoice = "all" | "asked" | "off";

export interface FolderAccessController {
  /** Undefined: the app asks for no files, and has no row. */
  readonly asks: readonly AskedFolder[] | undefined;
  readonly choice: FolderChoice;
  /** The app was allowed all folders before, which can be kept as long as it is not changed. */
  readonly isAllHeld: boolean;
  /** The app is open with what it had: the change reaches it when it is next opened. */
  readonly isForNextStart: boolean;
  readonly onChoose: (choice: FolderChoice) => void;
}

export const useFolderAccess = controller(function useFolderAccess(appId: string): FolderAccessController {
  const [choice, setChoice] = useState<FolderChoice>("asked");
  return { asks: SAMPLE_ASKS[appId], choice, isAllHeld: false, isForNextStart: choice !== "asked", onChoose: setChoice };
});
