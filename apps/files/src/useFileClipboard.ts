import { join, relative, sep } from "node:path";
import { useMemo, useState } from "react";
import { controller } from "@rouge-kit/react";
import { copy as write, readClipboard, useClipboard } from "./clipboard.ts";
import type { FolderCache, FolderEntry, FolderSnapshot } from "./folderCache.ts";

/** What a window needs for Copy and Paste: only the account's Files folder has it. */
export interface ClipboardWriter {
  readonly home: string;
  readonly paste: FolderCache["paste"];
}

type Answer = Awaited<ReturnType<FolderCache["paste"]>>;

export interface FileClipboardController {
  readonly canPaste: boolean;
  /** Why the last Copy or Paste did nothing. */
  readonly problem: Exclude<Answer, { kind: "queued" | "canceled" }> | undefined;
  readonly canCopy: (keys: readonly string[]) => boolean;
  readonly copy: (keys: readonly string[]) => Promise<void>;
  readonly paste: () => Promise<void>;
  readonly clearProblem: () => void;
}

export const useFileClipboard = controller(function useFileClipboard(
  path: string, snapshot: FolderSnapshot | undefined, byName: ReadonlyMap<string, FolderEntry>,
  writer: ClipboardWriter | undefined, isDisabled: boolean,
): FileClipboardController {
  const { hasFiles } = useClipboard();
  const visit = useMemo(() => Symbol(), [writer, path]);
  const [last, setLast] = useState<{ visit: symbol; problem: FileClipboardController["problem"] }>();
  const canUse = !isDisabled && !!writer && !!snapshot && !snapshot.error;
  // Files and folders. A link is copied only as part of a folder. A name that is not text has no
  // path to hand on.
  const canCopy = (keys: readonly string[]) => canUse && keys.length > 0 && keys.every(key => {
    const kind = byName.get(key)?.kind;
    return (kind === "file" || kind === "directory") && !key.startsWith("\0");
  });
  const copy = async (keys: readonly string[]) => {
    if (!canCopy(keys)) {
      return;
    }
    setLast(undefined);
    const isTaken = await write({ files: keys.map(key => join(writer!.home, path, key)) }).catch(() => false);
    if (!isTaken) {
      setLast({ visit, problem: { kind: "failed", code: "EIO" } });
    }
  };
  const paste = async () => {
    if (!canUse || !hasFiles) {
      return;
    }
    setLast(undefined);
    let answer: Answer;
    try {
      // Nothing is awaited before this: Kit reads only for the press being handled.
      const { files } = await readClipboard();
      // Something that is no file was copied since.
      if (!files.length) {
        return;
      }
      const names = files.map(file => relative(writer!.home, file).split(sep).join("/"));
      answer = await writer!.paste(names, { path, listing: snapshot! });
    } catch {
      answer = { kind: "failed", code: "EIO" };
    }
    if (answer.kind !== "queued" && answer.kind !== "canceled") {
      setLast({ visit, problem: answer });
    }
  };
  return {
    canPaste: canUse && hasFiles,
    problem: last?.visit === visit ? last.problem : undefined,
    canCopy,
    copy,
    paste,
    clearProblem: () => setLast(undefined),
  };
});
