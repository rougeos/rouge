import { join, relative, sep } from "node:path";
import { useEffect, useMemo, useState } from "react";
import { ClipboardError, controller } from "@rouge-kit/react";
import { accountPath, HOME_PATH, isLookOnly } from "./accountPlaces.ts";
import type { ClipboardProblem } from "./clipboardText.ts";
import type { FolderCache, FolderEntry, FolderSnapshot } from "./folderCache.ts";
import { useSystemClipboard } from "./useSystemClipboard.ts";

/** What a window needs for Copy and Paste: only the account's Files folder has it. */
export interface ClipboardWriter {
  readonly home: string;
  readonly paste: FolderCache["paste"];
  readonly takesFiles?: FolderCache["takesFiles"];
  /** Given where a quick paste shows no window (pasteDelay.ts): what it arrived as is then selected. */
  readonly whenCopied?: (ids: readonly string[]) => Promise<readonly string[]>;
}

type Answer = Awaited<ReturnType<FolderCache["paste"]>> | { readonly kind: ClipboardProblem };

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
  const clipboard = useSystemClipboard();
  const { hasFiles } = clipboard;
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
  // Paste is not offered in a folder that nothing can be put into. Looked at again with its listing.
  const [refused, setRefused] = useState<symbol>();
  useEffect(() => {
    if (!hasFiles || !writer?.takesFiles) {
      return;
    }
    let isLeft = false;
    void writer.takesFiles(path).then(takes => {
      if (!isLeft) {
        setRefused(takes ? undefined : visit);
      }
    });
    return () => { isLeft = true; };
  }, [hasFiles, writer, path, visit, snapshot]);
  // Files and folders. A link is copied only as part of a folder. The clipboard takes paths that are
  // text: none for an item whose name, or whose folder's name, is not.
  // What Apps and Config hold is copied as any item is. Home's own rows are places, not items.
  const canCopy = (keys: readonly string[]) => canUse && path !== HOME_PATH && keys.length > 0 && keys.every(key => {
    const kind = byName.get(key)?.kind;
    return (kind === "file" || kind === "directory") && !join(path, key).includes("\0");
  });
  const copy = async (keys: readonly string[]) => {
    if (!canCopy(keys)) {
      return;
    }
    setLast(undefined);
    let kind: ClipboardProblem | undefined;
    try {
      kind = await clipboard.copy(keys.map(key => join(accountPath(writer!.home, path), key))) ? undefined : "notCopied";
    } catch {
      kind = "tooMany";
    }
    if (kind) {
      setLast({ visit, problem: { kind } });
    }
  };
  const paste = async () => {
    if (!canUse || isLookOnly(path) || !hasFiles) {
      return;
    }
    setLast(undefined);
    let answer: Answer;
    try {
      // Nothing is awaited before this: Kit reads only for the press being handled.
      const { files } = await clipboard.read();
      // Something that is no file was copied since.
      if (!files.length) {
        return;
      }
      const names = files.map(file => {
        const name = relative(writer!.home, file).split(sep).join("/");
        // Apps and Config stand beside Files, and what they hold may be copied from there.
        return /^\.\.\/(apps|config)\/./.test(name) ? name.slice(2) : name;
      });
      // Another program may name any file of this computer. Nothing is pasted unless all are ours.
      const isOutside = names.some(name => !name || name === ".." || name.startsWith("../"));
      answer = isOutside ? { kind: "outside" } : await writer!.paste(names, path);
    } catch (error) {
      answer = error instanceof ClipboardError && error.reason !== "notPressed"
        ? { kind: error.reason } : { kind: "failed", code: "EIO" };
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
    canPaste: canUse && !isLookOnly(path) && hasFiles && refused !== visit,
    problem: last?.visit === visit ? last.problem : undefined,
    canCopy,
    copy,
    paste,
    clearProblem: () => setLast(undefined),
  };
});
