// Whether this account has its private Trash: the sidebar's controller
// (kit/docs/app-structure.md). Files only looks, and never makes one.
import { useContext, useEffect, useState } from "react";
import { controller } from "@rouge-kit/react";
import { FolderCacheContext } from "./useFolder.ts";

export const useTrashPlace = controller(function useTrashPlace(): boolean {
  const reader = useContext(FolderCacheContext)?.trashReader;
  const [found, setFound] = useState<typeof reader>(undefined);
  useEffect(() => {
    if (!reader) return;
    let isWanted = true;
    void reader.openHomeTrash().then(async trash => {
      if (!trash) return;
      await trash.directory.close();
      if (isWanted) setFound(() => reader);
    }).catch(() => {});
    return () => { isWanted = false; };
  }, [reader]);
  return !!reader && found === reader;
});
