import { join, relative, sep } from "node:path";
import { useEffect, useMemo, useState } from "react";
import { controller } from "@rouge-kit/react";
import { copy as write, readClipboard, useClipboard } from "./clipboard.ts";
import type { FolderCache, FolderEntry, FolderSnapshot } from "./folderCache.ts";

/** What a window needs for Copy and Paste: only the account's Files folder has it. */
export interface ClipboardWriter {
  readonly home: string;
  readonly paste: FolderCache["paste"];
  /** Given where a quick paste shows no window (pasteDelay.ts): what it arrived as is then selected. */
  readonly whenCopied?: (ids: readonly string[]) => Promise<readonly string[]>;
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
  selected: readonly string[], select: (keys: string[]) => void,
): FileClipboardController {
  const { hasFiles } = useClipboard();
  const visit = useMemo(() => Symbol(), [writer, path]);
  const [last, setLast] = useState<{ visit: symbol; problem: FileClipboardController["problem"] }>();
  // What a paste brought, until the listing has it. A selection made since is the person's.
  const [arrived, setArrived] = useState<{ visit: symbol; selected: readonly string[]; names: readonly string[] }>();
  useEffect(() => {
    if (!arrived) {
      return;
    }
    if (arrived.visit !== visit || arrived.selected !== selected) {
      setArrived(undefined);
    } else if (arrived.names.every(name => byName.has(name))) {
      setArrived(undefined);
      select([...arrived.names]);
    }
  }, [arrived, visit, selected, byName, select]);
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
      answer = await writer!.paste(names, path);
    } catch {
      answer = { kind: "failed", code: "EIO" };
    }
    if (answer.kind !== "queued" && answer.kind !== "canceled") {
      setLast({ visit, problem: answer });
    } else if (answer.kind === "queued" && writer!.whenCopied) {
      const names = await writer!.whenCopied(answer.ids);
      if (names.length) {
        setArrived({ visit, selected, names });
      }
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
