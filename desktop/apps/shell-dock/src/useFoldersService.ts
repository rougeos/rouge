// The dock's service while the dock is there (T780, foldersService.ts): it tells which folders are kept
// and what is set for the dock (T3183), and has the changes that a program of the person asks for written.
import { useEffect, useRef } from "react";
import { controller, log } from "@rouge-kit/react";
import { addonPath } from "@rouge-kit/react/platform";
import { DOCK_INTERFACE, serveFolders, type DockChange, type FoldersService, type TrashReport } from "./foldersService.ts";
import { filesFolder } from "./openFolderItem.ts";
import type { KeepOutcome, KeptFolder } from "./tables.ts";

//
// Types.
//

export interface FoldersServiceInput {
  /** Undefined until it is known where the folders are: until then there is no service. */
  readonly folders: readonly KeptFolder[] | undefined;
  /** As they are when it is called. What is told comes from here, so that an older list is never told last. */
  readonly foldersNow: () => readonly KeptFolder[];
  readonly onKeep: (path: Uint8Array, isKept: boolean) => Promise<KeepOutcome>;
  readonly size: number | undefined;
  readonly isHiding: boolean;
  readonly isFull: boolean;
  /** The size and whether it hides, as they are when it is called. */
  readonly settingsNow: () => { readonly size: number; readonly isHiding: boolean };
  readonly onSet: (change: DockChange) => Promise<void>;
  readonly onTrash: (report: TrashReport | undefined) => void;
}

//
// Constants.
//

/** Before it is started again, once it is over by itself. */
const AGAIN_MS = 5000;

//
// Controller.
//

export const useFoldersService = controller(function useFoldersService(input: FoldersServiceInput): void {
  const { folders, foldersNow, onKeep, size, isHiding, isFull, settingsNow, onSet, onTrash } = input;
  const isKnown = folders !== undefined;
  const latest = useRef({ isKnown, foldersNow, onKeep, isFull, settingsNow, onSet, onTrash });
  latest.current = { isKnown, foldersNow, onKeep, isFull, settingsNow, onSet, onTrash };
  const service = useRef<FoldersService | undefined>(undefined);

  useEffect(() => {
    const runtime = process.env.XDG_RUNTIME_DIR;
    if (!isKnown || !runtime) {
      return;
    }
    let again: ReturnType<typeof setTimeout> | undefined;
    const onEnded = (why: string) => {
      log(`[dock] its service ended: ${why}`);
      service.current = undefined;
      again = setTimeout(start, AGAIN_MS);
    };
    const start = () => {
      try {
        service.current = serveFolders({
          socket: `${runtime}/${DOCK_INTERFACE}`,
          home: filesFolder(),
          folders: () => latest.current.foldersNow(),
          // It is not known where the folders are from the drawing on, and the service ends a moment later.
          onKeep: (path, isKept) => (latest.current.isKnown ? latest.current.onKeep(path, isKept) : undefined),
          settings: () => ({ ...latest.current.settingsNow(), isFull: latest.current.isFull }),
          onSet: change => latest.current.onSet(change),
          peerModule: addonPath(),
          onTrash: report => latest.current.onTrash(report),
          onEnded,
        });
      } catch (error) {
        onEnded((error as Error).name);
      }
    };
    start();
    return () => {
      clearTimeout(again);
      service.current?.end();
      service.current = undefined;
      latest.current.onTrash(undefined);
    };
  }, [isKnown]);

  useEffect(() => {
    service.current?.tell();
  }, [folders, size, isHiding, isFull]);
});
