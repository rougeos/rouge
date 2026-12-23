import { loadHost } from "@rouge-kit/react/platform";
import { pathBytes, type FilePath } from "./filePath.ts";
import { openResult, type OpenResult } from "./results.ts";

/** The most files that one call takes. Past it nothing opens: say so before asking. */
export const MAX_FILES = 256;

export interface OpenOptions {
  /** Gives the request up, for a caller that stops waiting. The promise settles at once: a file is
   *  `canceled` if it was not handed over, which it then never is, else `noAnswer`, the app having
   *  or not having it. One that was answered already keeps its answer. */
  readonly signal?: AbortSignal;
}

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
  const host = loadHost();
  if (!host.openFiles || !host.OpenRequest) {
    throw new Error("opening files: the native module is older than @rouge-kit/apps; build it again");
  }
  const signal = options?.signal;
  if (signal?.aborted) {
    return paths.map(() => ({ kind: "canceled" }));
  }
  const request = new host.OpenRequest(paths.length);
  const asked = host.openFiles(bytes, appId, request).then((answers) => answers.map(openResult));
  if (!signal) {
    return asked;
  }
  return new Promise((resolve, reject) => {
    const giveUp = () => resolve(request.giveUp().map(openResult));
    signal.addEventListener("abort", giveUp, { once: true });
    asked.then(resolve, reject).finally(() => signal.removeEventListener("abort", giveUp));
  });
}
