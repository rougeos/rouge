// Who is linked to which development environment, kept current (T2357): `Links()` and `List()` in one
// value (environments.ts). The service replaces its `requests` file at every change of the links and of
// the environments; the file's words mean nothing, and each replacement is a reason to read. It is
// followed as stateFile.ts says, so nothing polls.
//
// One reading at a time; what comes meanwhile is one more after it. A reading that fails leaves the
// value `unknown`, never the links from before, and a refusal is a value of its own, never an empty
// list. One that was closed with no answer is tried again after a pause; any other waits for the
// file's next word, or `refresh`.
//
// The value names apps and environments: it is in no log line and no error.
import type { LinksRead, LinksState } from "./environments.ts";
import { FIRST_PAUSE_MS, LAST_PAUSE_MS } from "./followAlways.ts";
import { followStateFile, type Followed } from "./stateFile.ts";
import type { OwnSource } from "./sources.ts";

/** The file holds one number. */
const MAX_FILE = 256;

/** The source over `read`, asked again as `file` says. `following` gets each watch of it, for who has
 *  to have it read again (`reread`, stateFile.ts). */
export function environmentLinksListOf(file: string, read: () => Promise<LinksRead>, following: Set<Followed>): OwnSource<LinksState> {
  return {
    family: `environments ${file}`,
    name: "environments.links",
    observe: (onValue, onNoService, onUnknown) => {
      let isOver = false;
      let isReading = false;
      /** Something changed during a reading. */
      let hasNews = false;
      /** `refresh` calls that no reading has begun after. */
      let waiting: (() => void)[] = [];
      /** Those of the reading that is under way: the watch's end settles them too. */
      let asked: (() => void)[] = [];
      let told: string | undefined;
      let pauseMs = FIRST_PAUSE_MS;
      let retry: ReturnType<typeof setTimeout> | undefined;

      const ask = async () => {
        if (isReading) {
          hasNews = true;
          return;
        }
        if (isOver) return;
        clearTimeout(retry);
        isReading = true;
        let isClosedNow = false;
        do {
          hasNews = false;
          asked = waiting;
          waiting = [];
          const answer = await read();
          if (isOver) return;
          isClosedNow = answer.kind === "notRead" && (answer.reason === "closed" || answer.reason === "noConnection");
          if (answer.kind === "read" || answer.kind === "refused") {
            pauseMs = FIRST_PAUSE_MS;
            const text = JSON.stringify(answer);
            if (text !== told) onValue(answer);
            told = text;
          } else {
            told = undefined;
            if (answer.kind === "noService") onNoService();
            else onUnknown();
          }
          for (const resolve of asked) resolve();
        } while (hasNews || waiting.length > 0);
        isReading = false;
        if (isClosedNow) {
          retry = setTimeout(ask, pauseMs);
          pauseMs = Math.min(LAST_PAUSE_MS, pauseMs * 2);
        }
      };

      // The first word of the watch is the first reading. A file that is not there, and a folder
      // that is not, are read for too: the service may be there and have written nothing yet.
      const followed = followStateFile({ file, maxBytes: MAX_FILE, read: (text) => text }, () => void ask(), () => void ask(), () => void ask());
      const own: Followed = {
        end: () => {
          isOver = true;
          clearTimeout(retry);
          followed.end();
          for (const resolve of [...asked, ...waiting]) resolve();
          waiting = [];
        },
        refresh: () => new Promise<void>((resolve) => {
          if (isOver) return resolve();
          waiting.push(resolve);
          void ask();
        }),
      };
      following.add(own);
      return () => {
        following.delete(own);
        own.end();
      };
    },
  };
}
