import { loadHost } from "@rouge-kit/react/platform";
import { pathBytes, type FilePath } from "./filePath.ts";
import { resultOf, type OpenResult } from "./results.ts";

export interface OpenOptions {
  /** Gives the request up, for a caller that stops waiting. The promise settles at once:
   *  `cancelled` if nothing was handed over, which then never is, else `noAnswer`, the app having
   *  or not having the file. */
  readonly signal?: AbortSignal;
}

/**
 * Opens a file in the app that is the default for its kind: a double click, Open. Shows no
 * window: with no default the answer is `needsChoice`, and nothing was opened.
 *
 * It answers when the app has taken the file, usually well within a second. **It can take about 35
 * seconds**, with nothing to show for it: 10 for a disk that wakes slowly or never answers, 10
 * for the app to start and 12 for its answer. So the caller shows that it waits, does not send the
 * same open twice, and passes a `signal` if the person can stop it.
 *
 * Rejects only for a mistake in the caller's code (a path that is not absolute) or a native module
 * that is missing or older than this package.
 */
export async function openFile(path: FilePath, options?: OpenOptions): Promise<OpenResult> {
  return open(path, undefined, options);
}

/** Opens a file in this app, once: a line of the Open With menu. Changes no default. Its answers
 *  and its times are {@link openFile}'s. */
export async function openFileWith(path: FilePath, appId: string, options?: OpenOptions): Promise<OpenResult> {
  if (typeof appId !== "string") {
    throw new TypeError("expected an app's id");
  }
  return open(path, appId, options);
}

async function open(path: FilePath, appId: string | undefined, options: OpenOptions | undefined): Promise<OpenResult> {
  const bytes = pathBytes(path);
  const host = loadHost();
  if (!host.openFile || !host.OpenRequest) {
    throw new Error("opening a file: the native module is older than @rouge-kit/apps; build it again");
  }
  const signal = options?.signal;
  if (signal?.aborted) {
    return { kind: "cancelled" };
  }
  const request = new host.OpenRequest();
  const asked = host.openFile(bytes, appId, request).then((answer) => resultOf(answer) as OpenResult);
  if (!signal) {
    return asked;
  }
  return new Promise((resolve, reject) => {
    const giveUp = () => {
      const app = request.giveUp();
      resolve(app ? { kind: "noAnswer", app } : { kind: "cancelled" });
    };
    signal.addEventListener("abort", giveUp, { once: true });
    asked.then(resolve, reject).finally(() => signal.removeEventListener("abort", giveUp));
  });
}
