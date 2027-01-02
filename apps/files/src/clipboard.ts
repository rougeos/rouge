// The one place where Files reads and writes what a person copied (T3072). The three calls have the
// shapes of Kit's clipboard for files (T3076), which is not here yet: until it is, what is copied is
// held here, for every window of this Files, and no other app sees it. The change to Kit's is a
// change of this file alone.
import { useSyncExternalStore } from "react";

export interface ClipboardFiles {
  /** Absolute paths, in order. Any program may have put them there: they are only a wish. */
  readonly files: readonly string[];
  readonly text: string | undefined;
}

let copied: readonly string[] = [];
const listeners = new Set<() => void>();

function subscribe(notify: () => void) {
  listeners.add(notify);
  return () => { listeners.delete(notify); };
}

/** False when the system refuses. It rejects only for a mistake of the caller. */
export async function copy({ files }: Pick<ClipboardFiles, "files">): Promise<boolean> {
  copied = [...files];
  listeners.forEach(notify => notify());
  return true;
}

/** Only for a press, a key or a command being handled: call it before anything is awaited. It
 *  rejects when the clipboard cannot be read (too large, a name that is not text, no answer). */
export async function readClipboard(): Promise<ClipboardFiles> {
  return { files: copied, text: undefined };
}

export function useClipboard(): { readonly hasFiles: boolean } {
  const hasFiles = useSyncExternalStore(subscribe, () => copied.length > 0);
  return { hasFiles };
}
