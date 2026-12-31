// One folder, asked of the person with the desktop's standard dialog (T2943): the request that every
// app makes, `org.freedesktop.portal.FileChooser` (desktop/portal/docs/file-dialogs.md). The bus is
// the native module's (backend-rune, bus/chooser.rs), and what an answer means is
// kit_core::folder_choice.
import { loadHost, type NativeHost } from "@rouge-kit/react/platform";
import type { OwnSource } from "./sources.ts";

/** A folder's absolute path: text where its bytes are UTF-8, else the bytes themselves. */
export type ChosenPath = string | Uint8Array;

export interface FolderChooser {
  /** Whether a folder can be chosen here. False where the desktop has no file dialogs, and always in a
   *  sandbox, where no real path can be had: who looks here first never gets `sandboxed`. */
  readonly isAvailable: boolean;
}

export interface ChooseFolderOptions {
  /** The dialog's title, in the person's language (`t.string`). */
  readonly title: string;
  /** Where the dialog starts. A hint only: one that is not there is passed over. */
  readonly folder?: ChosenPath;
  /** Gives the request up: the dialog goes, and the answer is `canceled`. */
  readonly signal?: AbortSignal;
}

export type ChooseFolderResult =
  /** The folder's real path. No promise that a service accepts it: it checks again. */
  | { readonly kind: "chosen"; readonly folder: ChosenPath }
  /** By the person, by the signal, or as the window it was asked over closed. */
  | { readonly kind: "canceled" }
  /** No dialog could be had, or it ended with no choice: also where the dialog's service ended while
   *  the person was looking at it, so the app may be asked again. Not an error: show nothing in red. */
  | { readonly kind: "unavailable" }
  /** A dialog from this call is still open. This call did nothing. */
  | { readonly kind: "busy" }
  /** This app is in a sandbox, where no real path can be had. Never for an app of the system, and
   *  never where `folderChooser` was looked at first: it says `isAvailable` false there. */
  | { readonly kind: "sandboxed" };

const NONE: FolderChooser = { isAvailable: false };
const SOME: FolderChooser = { isAvailable: true };

// No native module, or one from before this: nothing to ask.
function host(): NativeHost | undefined {
  try {
    return loadHost();
  } catch {
    return undefined;
  }
}

/**
 * Whether a folder can be chosen on this computer: for a button that is on or off from the start.
 * Read with `useSystemValue` in a controller: `unknown` until the first answer, then a `value`. Never
 * `noService`. It opens no dialog and starts no app; it starts the desktop's portal where that does
 * not run. Asked again only when the portal is started anew.
 *
 * It says that the desktop has file dialogs set up, not that Files answers: where Files is missing or
 * broken, `chooseFolder` says `unavailable`.
 */
export const folderChooser: OwnSource<FolderChooser> = {
  family: "folderChooser",
  name: "folderChooser",
  observe: onValue => {
    let isOver = false;
    const watch = host()?.followFolderChooser?.(isAvailable => {
      if (!isOver) onValue(isAvailable ? SOME : NONE);
    });
    if (!watch) {
      queueMicrotask(() => {
        if (!isOver) onValue(NONE);
      });
    }
    return () => {
      isOver = true;
      watch?.stop();
    };
  },
};

/**
 * Asks the person for one folder with the desktop's dialog. The dialog belongs to the app's window
 * that has the keyboard, else to the one used last. It settles when the person is done: there is no
 * time limit. One at a time in a process.
 *
 * Call it for a press of the person's. It rejects only for a mistake of the caller's, or an old
 * native module.
 */
export async function chooseFolder({ title, folder, signal }: ChooseFolderOptions): Promise<ChooseFolderResult> {
  if (signal?.aborted) return { kind: "canceled" };
  const native = loadHost();
  if (!native.chooseFolder || !native.FolderRequest) {
    throw new Error("chooseFolder: the native module is older than @rouge-kit/system; build it again");
  }
  const request = new native.FolderRequest();
  const giveUp = (): void => request.giveUp();
  signal?.addEventListener("abort", giveUp, { once: true });
  try {
    const start = typeof folder === "string" ? Buffer.from(folder) : folder;
    const answer = await native.chooseFolder(title, start, request);
    // The native module says only what the type has.
    return answer.folder ? { kind: "chosen", folder: toPath(answer.folder) } : ({ kind: answer.kind } as ChooseFolderResult);
  } finally {
    signal?.removeEventListener("abort", giveUp);
  }
}

function toPath(bytes: Uint8Array): ChosenPath {
  const text = Buffer.from(bytes).toString();
  return Buffer.from(text).equals(bytes) ? text : bytes;
}
