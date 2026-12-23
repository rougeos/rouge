import type { FilePath } from "./filePath.ts";
import { openFiles, openFilesWith } from "./openFiles.ts";
import type { OpenOptions } from "./request.ts";
import type { OpenResult } from "./results.ts";

/**
 * Opens a file in the app that is the default for its kind: a double click, Open. Shows no
 * window: with no default the answer is `needsChoice`, and nothing was opened.
 *
 * It answers when the app has taken the file, usually well within a second. **It can take about 45
 * seconds**, with nothing to show for it: 10 for a disk that wakes slowly or never answers, 10
 * for the app to start and 22 for its answer. So the caller shows that it waits, does not send the
 * same open twice, and passes a `signal` if the person can stop it.
 *
 * Rejects only for a mistake in the caller's code (a path that is not absolute) or a native module
 * that is missing or older than this package.
 */
export async function openFile(path: FilePath, options?: OpenOptions): Promise<OpenResult> {
  const [result] = await openFiles([path], options);
  return result!;
}

/** Opens a file in this app, once: a line of the Open With menu. Changes no default. Its answers
 *  and its times are {@link openFile}'s. */
export async function openFileWith(path: FilePath, appId: string, options?: OpenOptions): Promise<OpenResult> {
  const [result] = await openFilesWith([path], appId, options);
  return result!;
}
