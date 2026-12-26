import { loadHost } from "@rouge-kit/react/platform";
import { pathBytes, type FilePath } from "./filePath.ts";
import { MAX_FILES } from "./openFiles.ts";
import { appsResult, commonApps, type AppsResult, type SelectionAppsResult } from "./results.ts";

/** The apps for a selection, for the Open With menu: those of each file, and those that every file
 *  has. Starts nothing. Up to about 10 seconds, for a disk that does not answer. */
export async function appsForFiles(paths: readonly FilePath[]): Promise<SelectionAppsResult> {
  if (paths.length > MAX_FILES) {
    return { kind: "tooMany" };
  }
  const files = await appsForEach(paths);
  return { kind: "files", files, common: commonApps(files) };
}

/** What is said of each file, in their order. */
export async function appsForEach(paths: readonly FilePath[]): Promise<readonly AppsResult[]> {
  const bytes = paths.map(pathBytes);
  const host = loadHost();
  if (!host.appsForFiles) {
    throw new Error("the apps for files: the native module is older than @rouge-kit/apps; build it again");
  }
  return (await host.appsForFiles(bytes)).map(appsResult);
}
