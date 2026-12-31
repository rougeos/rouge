// The service wants absolute text paths. Kit follows redirects and gives
// standard folders relative to Home, with raw bytes for names that are not text.
import { homedir } from "node:os";
import { join } from "node:path";
import { controller } from "@rouge-kit/react";
import { folders, useSystemValue, type FolderPath } from "@rouge-kit/system";

export interface ProjectsFolderController {
  readonly isPending: boolean;
  readonly path: string | undefined;
}

export function absoluteFolder(path: FolderPath | undefined) {
  return typeof path === "string" ? join(homedir(), "user", path) : undefined;
}

export const useProjectsFolder = controller(function useProjectsFolder(): ProjectsFolderController {
  const standard = useSystemValue(folders.standard);
  return {
    isPending: standard.kind === "unknown",
    path: standard.kind === "value" ? absoluteFolder(standard.value.projects) : undefined,
  };
});
