import { appsForEach } from "./appsForFiles.ts";
import type { FilePath } from "./filePath.ts";
import type { AppsResult } from "./results.ts";

/** The apps that declare the file's kind, and the default among them, for the Open With menu.
 *  Starts nothing. Up to about 10 seconds, for a disk that does not answer. */
export async function appsForFile(path: FilePath): Promise<AppsResult> {
  const [result] = await appsForEach([path]);
  return result!;
}
