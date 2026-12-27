// A folder an operation of this package opened, as the app has it: its descriptor, and its path for
// Node's own calls, given only for as long as something is known to use it (README.md).
import type { NativeOpenedFile } from "@rouge-kit/react/platform";
import { openFile, type OpenFile } from "./openFile.ts";

/** How a use of a folder ended. */
export type FolderUse<T> =
  | { readonly kind: "used"; readonly value: T }
  /** `close` was called: nothing was run. */
  | { readonly kind: "retired" }
  /** The system has no path to an open folder (it is not Linux): nothing was run. */
  | { readonly kind: "unsupported" };

/** A folder open for reading, which whoever opened it closes. It is taken wherever an open
 *  directory is. */
export interface Folder extends OpenFile {
  /** Runs `task` with a path that leads to this folder and to no other, for Node's own calls:
   *  `readdir`, `lstat`, `watch`. The path is good until `task` has ended, never after it. `signal`
   *  is aborted when `close` is called: a long task stops then. */
  readonly use: <T>(task: (path: string, signal: AbortSignal) => T | Promise<T>) => Promise<FolderUse<T>>;
  /** Ends new uses at once (`fd` reads -1), and closes the folder when the last one has ended. So
   *  never await it inside a `use` of the same folder. A second call gives the same promise. */
  readonly close: () => Promise<void>;
}

/** `caller` names the operation in the warning of a folder that was never closed. */
export function openedFolder(native: NativeOpenedFile, caller: string): Folder {
  const file = openFile(native, caller);
  const retired = new AbortController();
  let uses = 0;
  let onIdle: (() => void) | undefined;
  const idle = new Promise<void>(resolve => {
    onIdle = resolve;
  });
  let closed: Promise<void> | undefined;
  const close = () => {
    if (!closed) {
      // The promise is there before the signal is aborted: what listens to it can call `close`.
      closed = idle.then(() => file.close());
      retired.abort();
      if (uses === 0) {
        onIdle?.();
      }
    }
    return closed;
  };
  return {
    get fd() {
      return retired.signal.aborted ? -1 : file.fd;
    },
    use: async task => {
      if (retired.signal.aborted) {
        return { kind: "retired" };
      }
      if (process.platform !== "linux") {
        return { kind: "unsupported" };
      }
      uses += 1;
      try {
        return { kind: "used", value: await task(`/proc/self/fd/${file.fd}`, retired.signal) };
      } finally {
        uses -= 1;
        if (uses === 0 && closed) {
          onIdle?.();
        }
      }
    },
    close,
  };
}
