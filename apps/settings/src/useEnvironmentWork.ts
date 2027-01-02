// What is done to a whole environment: its download tried again, Restart, Rebuild and Remove, and how
// far each is. A design round (T3155): the service's calls are joined to it once the design is right,
// and until then nothing is offered outside the canvas.
import { controller } from "@rouge-kit/react";
import type { SetupFailure } from "@rouge-kit/system/environments";

//
// Types.
//

export type EnvironmentWork =
  /** What runs in it is being ended: the row and the list say that, and not that it starts. */
  | { readonly kind: "restarting" }
  | { readonly kind: "restartFailed" }
  /** The new system is downloaded, then built, and the old one stays in use with all that runs in it.
   *  What runs is ended only as the new one takes its place ("replacing"), which is short and can't
   *  be canceled. Only the download has amounts. */
  | {
      readonly kind: "rebuilding";
      readonly phase: "downloading" | "building" | "replacing";
      readonly received?: number;
      readonly total?: number;
      readonly isWaitingForNetwork?: true;
    }
  /** The environment is as it was, but what ran in it may have been ended. */
  | { readonly kind: "rebuildFailed"; readonly reason: SetupFailure }
  | { readonly kind: "removing" }
  | { readonly kind: "removeFailed" };

/** Each call is undefined while it cannot be made. */
export interface EnvironmentWorkController {
  readonly workOf: (environment: string) => EnvironmentWork | undefined;
  /** False for one from before homes were kept apart, until it has started once. */
  readonly canRebuild: (environment: string) => boolean;
  readonly download: ((environment: string) => void) | undefined;
  /** Ends what runs in it. It starts again only at its next use, so nothing may say that it runs. */
  readonly restart: ((environment: string) => void) | undefined;
  readonly rebuild: ((environment: string) => void) | undefined;
  /** Until the new system takes the old one's place. */
  readonly cancelRebuild: ((environment: string) => void) | undefined;
  readonly remove: ((environment: string) => void) | undefined;
}

//
// Controller.
//

const NOTHING: EnvironmentWorkController = {
  workOf: () => undefined,
  canRebuild: () => false,
  download: undefined,
  restart: undefined,
  rebuild: undefined,
  cancelRebuild: undefined,
  remove: undefined,
};

export const useEnvironmentWork = controller(
  function useEnvironmentWork(): EnvironmentWorkController {
    return NOTHING;
  },
);
