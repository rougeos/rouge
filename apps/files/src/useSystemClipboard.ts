import { controller, native, useClipboard, type ClipboardRead } from "@rouge-kit/react";

export interface SystemClipboardController {
  readonly hasFiles: boolean;
  /** False when the clipboard does not take them. Rejects when their names are too many for it. */
  readonly copy: (files: readonly string[]) => Promise<boolean>;
  /** Only for a press, a key or a command being handled: call it before anything is awaited. */
  readonly read: () => Promise<ClipboardRead>;
}

/** The system's clipboard, the one place where what a person copied is kept (T3072): every window of
 *  Files and every program sees the same. The names go with the files, as their text. */
export const useSystemClipboard = controller(function useSystemClipboard(): SystemClipboardController {
  const { hasFiles } = useClipboard();
  return { hasFiles, copy: files => native.copy({ files }), read: () => native.readClipboard() };
});
