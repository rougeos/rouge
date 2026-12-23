import { loadHost } from "@rouge-kit/react/platform";
import { pathBytes, type FilePath } from "./filePath.ts";
import { resultOf, type AppsResult } from "./results.ts";

/** The apps that declare the file's kind, and the default among them, for the Open With menu.
 *  Starts nothing. Up to 10 seconds, for a disk that does not answer. */
export async function appsForFile(path: FilePath): Promise<AppsResult> {
  const bytes = pathBytes(path);
  const host = loadHost();
  if (!host.appsForFile) {
    throw new Error("appsForFile: the native module is older than @rouge-kit/apps; build it again");
  }
  return resultOf(await host.appsForFile(bytes)) as AppsResult;
}
