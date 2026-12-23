// The apps that keep the screen on (T868, D241), for the menu bar's sign: the menu bar's controller
// (kit/docs/app-structure.md).
//
// The compositor decides who counts and says it on the feed, by the system's name for each app; the
// bar answers with one line to stop an app or to allow it again, and the feed's next state is the
// only reply. The compositor does not say it yet, so there is none: the sign is on the canvas only,
// over fakes, until its design is settled.
import { controller } from "@rouge-kit/react";

//
// Types.
//

export interface AwakeApp {
  readonly id: string;
  /** Its name in the person's language, from its installed entry. */
  readonly name: string;
  /** The person has stopped it: it still asks, and the screen may turn off all the same. */
  readonly isStopped: boolean;
}

export interface AwakeAppsController {
  /** The apps that ask for the screen to stay on while their window is seen. */
  readonly apps: readonly AwakeApp[];
  /** Until it is allowed again, or has quit. */
  readonly stop: (id: string) => void;
  readonly allow: (id: string) => void;
}

//
// Controller.
//

export const useAwakeApps = controller(function useAwakeApps(): AwakeAppsController {
  return { apps: [], stop: () => {}, allow: () => {} };
});
