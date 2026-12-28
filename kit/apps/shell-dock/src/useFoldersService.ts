// The dock's service for its folders while the dock is there (T780, foldersService.ts): it tells which
// folders are kept, and has the changes that a program of the person asks for written.
import { useEffect, useRef } from "react";
import { controller, log } from "@rouge-kit/react";
import { DOCK_INTERFACE, serveFolders, type FoldersService } from "./foldersService.ts";
import { home } from "./openFolderItem.ts";
import type { KeepOutcome, KeptFolder } from "./tables.ts";

//
// Types.
//

export interface FoldersServiceInput {
  /** Undefined until it is known where the folders are: whoever asks waits. */
  readonly folders: readonly KeptFolder[] | undefined;
  readonly onKeep: (path: Uint8Array, isKept: boolean) => Promise<KeepOutcome>;
}

//
// Constants.
//

/** Before it is started again, once it is over by itself. */
const AGAIN_MS = 5000;

//
// Controller.
//

export const useFoldersService = controller(function useFoldersService({ folders, onKeep }: FoldersServiceInput): void {
  const latest = useRef({ folders, onKeep });
  latest.current = { folders, onKeep };
  const service = useRef<FoldersService | undefined>(undefined);
  const isKnown = folders !== undefined;

  useEffect(() => {
    const runtime = process.env.XDG_RUNTIME_DIR;
    if (!isKnown || !runtime) {
      return;
    }
    let again: ReturnType<typeof setTimeout> | undefined;
    const start = () => {
      const started = serveFolders({
        socket: `${runtime}/${DOCK_INTERFACE}`,
        home: home(),
        onKeep: (path, isKept) => latest.current.onKeep(path, isKept),
        onEnded: why => {
          log(`[dock] the folders' service ended: ${why}`);
          service.current = undefined;
          again = setTimeout(start, AGAIN_MS);
        },
      });
      service.current = started;
      started.tell(latest.current.folders ?? []);
    };
    start();
    return () => {
      clearTimeout(again);
      service.current?.end();
      service.current = undefined;
    };
  }, [isKnown]);

  useEffect(() => {
    if (folders) {
      service.current?.tell(folders);
    }
  }, [folders]);
});
