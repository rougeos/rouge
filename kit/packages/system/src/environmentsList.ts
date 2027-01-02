// The environments, and who is linked to which, kept current (T2357, T2871): the two followed values
// of environments.ts. The service replaces its `requests` file at every change of the links and of the
// environments; the file's words mean nothing, and each replacement is a reason to read. It is
// followed as stateFile.ts says. The bytes of an image's download do not replace it, so while one is
// being downloaded it is also read about once a second. Where the file is not there, as in a sandbox,
// the service says when to read (environmentsChanges.ts).
//
// One reading at a time; what comes meanwhile is one more after it. A reading that fails leaves the
// value `unknown`, never what was there before, and a refusal is a value of its own, never an empty
// list. One that was closed with no answer, or lost during a download, is tried again after a pause; any
// other waits for the file's next word, or `refresh`.
//
// The value names apps, folders and environments: it is in no log line and no error.
import type { Changes } from "./environmentsChanges.ts";
import type { EnvironmentsRead, EnvironmentsState, LinksRead, LinksState } from "./environments.ts";
import { retries, type Clock } from "./retry.ts";
import { followStateFile, type Followed } from "./stateFile.ts";
import type { OwnSource } from "./sources.ts";

/** The file holds one number. */
const MAX_FILE = 256;
/** How often it is read while an image is being downloaded. */
const FETCH_PAUSE_MS = 1000;

/** The source over `read`, asked again as `file` says. `following` gets each watch of it, for who has
 *  to have it read again (`reread`, stateFile.ts). `clock` times the next reading; `changes` is the
 *  service's word of a change, taken while there is no file. */
export function environmentsListOf<S extends LinksState | EnvironmentsState>(
  name: string, file: string, read: () => Promise<S | Exclude<LinksRead | EnvironmentsRead, LinksState | EnvironmentsState>>, following: Set<Followed>, clock: Clock, changes: Changes,
): OwnSource<S> {
  return {
    family: `${name} ${file}`,
    name,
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
      const pauses = retries({ clock });
      /** Calls off the next look at a download. */
      let stopLooking: (() => void) | undefined;
      /** Neither that look nor a retry is waited for any more. */
      const callOff = () => {
        pauses.cancel();
        stopLooking?.();
      };
      /** The last reading that was understood had a download under way. */
      let isFetching = false;

      /** Leaves the service's word of changes: there while there is no file. */
      let leave: (() => void) | undefined;

      const ask = async () => {
        if (isReading) {
          hasNews = true;
          return;
        }
        if (isOver) return;
        callOff();
        isReading = true;
        let isClosedNow = false;
        let isLost = false;
        do {
          hasNews = false;
          asked = waiting;
          waiting = [];
          const answer = await read();
          if (isOver) return;
          isClosedNow = answer.kind === "notRead" && (answer.reason === "closed" || answer.reason === "noConnection");
          isLost = answer.kind === "notRead";
          if (leave && (answer.kind === "read" || answer.kind === "refused")) changes.found();
          if (answer.kind !== "notRead") isFetching = answer.kind === "read" && answer.environments.some(({ setup }) => setup.kind === "fetching");
          if (answer.kind === "read" || answer.kind === "refused") {
            pauses.reset();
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
        // One that was lost during a download is asked again too: nothing else would say its end.
        if (isClosedNow || (isLost && isFetching)) {
          pauses.later(ask);
        } else if (!isLost && isFetching) {
          stopLooking = clock.after(FETCH_PAUSE_MS, ask);
        }
      };

      // The first word of the watch is the first reading. A file that is not there, and a folder
      // that is not, are read for too: the service may be there and have written nothing yet.
      const unfiled = () => {
        leave ??= changes.join(() => void ask());
        void ask();
      };
      const filed = () => {
        leave?.();
        leave = undefined;
        void ask();
      };
      const followed = followStateFile({ file, maxBytes: MAX_FILE, read: (text) => text }, filed, unfiled, unfiled);
      const own: Followed = {
        end: () => {
          isOver = true;
          callOff();
          followed.end();
          leave?.();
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
