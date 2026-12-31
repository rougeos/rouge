// Asking for a folder grants no access. Only the environment's own save
// can change its list, and it needs the exact path the chooser returned.
import { homedir } from "node:os";
import { useLayoutEffect, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import {
  chooseFolder,
  folderChooser,
  folders,
  useSystemValue,
  type StandardFolders,
} from "@rouge-kit/system";
import { absoluteFolder } from "./useProjectsFolder.ts";

export interface EnvironmentFoldersController {
  readonly home: string;
  readonly places: readonly {
    readonly kind: keyof StandardFolders;
    readonly path: string | undefined;
  }[];
  readonly canChoose: boolean;
  readonly isChoosing: boolean;
  readonly problem: "bytes" | "failed" | undefined;
  readonly choose: (title: string) => void;
}

export const useEnvironmentFolders = controller(function useEnvironmentFolders(
  paths: readonly string[],
  isDisabled: boolean,
  onChange: (paths: readonly string[]) => void,
): EnvironmentFoldersController {
  const standard = useSystemValue(folders.standard);
  const chooser = useSystemValue(folderChooser);
  const isAvailable = !isDisabled && chooser.kind === "value" && chooser.value.isAvailable;
  const request = useRef<AbortController | undefined>(undefined);
  const change = useRef(onChange);
  const [state, setState] = useState<"choosing" | "bytes" | "failed">();

  useLayoutEffect(() => {
    change.current = onChange;
  }, [onChange]);

  // A refresh may publish the same paths again. Only a real change retires
  // the outstanding choice. A path cannot contain a zero byte.
  const contents = paths.join("\0");
  useLayoutEffect(() => {
    setState(undefined);
    return () => {
      request.current?.abort();
      request.current = undefined;
    };
  }, [contents, isAvailable]);

  const choose = async (title: string) => {
    if (!isAvailable || request.current) {
      return;
    }
    const operation = new AbortController();
    request.current = operation;
    setState("choosing");
    const result = await chooseFolder({ title, signal: operation.signal }).catch(() => undefined);
    if (operation.signal.aborted) {
      return;
    }
    request.current = undefined;
    if (result?.kind !== "chosen") {
      setState(result ? undefined : "failed");
      return;
    }
    if (typeof result.folder !== "string") {
      setState("bytes");
      return;
    }
    setState(undefined);
    if (!paths.includes(result.folder)) {
      change.current([...paths, result.folder]);
    }
  };

  // When two standard places have the same path, Files uses the first.
  const kinds = ["documents", "downloads", "projects"] as const;
  return {
    home: homedir(),
    places:
      standard.kind === "value"
        ? kinds.map((kind) => ({ kind, path: absoluteFolder(standard.value[kind]) }))
        : [],
    canChoose: isAvailable && state !== "choosing",
    isChoosing: state === "choosing",
    problem: state === "choosing" ? undefined : state,
    choose,
  };
});
