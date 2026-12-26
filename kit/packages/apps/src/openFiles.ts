import { pathBytes, type FilePath } from "./filePath.ts";
import { ask, type OpenOptions } from "./request.ts";
import { openResult, type OpenResult } from "./results.ts";

/** The most files that one call takes. Past it nothing opens: say so before asking. */
export const MAX_FILES = 256;

/**
 * Opens each file in the app that is the default for its kind: Return on a selection. One answer
 * for each path, in the order of `paths`. Shows no window: a file with no default is answered
 * `needsChoice`, and the others open.
 *
 * The files that go to the same app go together, in their order, and the app takes or refuses them
 * together. An app that takes one file at a time is started once for each; one call starts at most
 * 16 programs, and the files of an app that would need more are answered `tooMany`.
 *
 * It answers when every app has. The apps are asked at the same time, so the times are those of
 * {@link openFile}, longer only for an app that is started once for each file.
 */
export async function openFiles(paths: readonly FilePath[], options?: OpenOptions): Promise<readonly OpenResult[]> {
  return open(paths, undefined, options);
}

/** Opens the files in this app, once: a line of the Open With menu. Changes no default. Its answers
 *  are {@link openFiles}'s. */
export async function openFilesWith(paths: readonly FilePath[], appId: string, options?: OpenOptions): Promise<readonly OpenResult[]> {
  if (typeof appId !== "string") {
    throw new TypeError("expected an app's id");
  }
  return open(paths, appId, options);
}

async function open(paths: readonly FilePath[], appId: string | undefined, options: OpenOptions | undefined): Promise<readonly OpenResult[]> {
  const bytes = paths.map(pathBytes);
  const answers = await ask(paths.length, options, (host, request) => host.openFiles?.(bytes, appId, request));
  return answers.map(openResult);
}
