// What is done to a whole environment: its download tried again, Restart, Rebuild and Remove, and how
// far each is. A design round (T3155): the service's calls are joined to it once the design is right,
// and until then nothing is offered outside the canvas.
import { controller } from "@rouge-kit/react";
import type { SetupFailure } from "@rouge-kit/system/environments";

//
// Types.
//

export type EnvironmentWork =
  | { readonly kind: "restarting" }
  | { readonly kind: "restartFailed" }
  /** The new system is on its way, told as a new environment's download is. The old one stays in use. */
  | {
      readonly kind: "rebuilding";
      readonly received?: number;
      readonly total?: number;
      readonly isWaitingForNetwork?: true;
    }
  /** The environment is as it was. */
  | { readonly kind: "rebuildFailed"; readonly reason: SetupFailure }
  | { readonly kind: "removing" }
  | { readonly kind: "removeFailed" };

/** Each call is undefined while it cannot be made. */
export interface EnvironmentWorkController {
  readonly workOf: (environment: string) => EnvironmentWork | undefined;
  /** False for one from before homes were kept apart, until it has started once. */
  readonly canRebuild: (environment: string) => boolean;
  /** The size of its home in bytes, which can come late or never. */
  readonly homeSizeOf: (environment: string) => number | undefined;
  readonly download: ((environment: string) => void) | undefined;
  readonly restart: ((environment: string) => void) | undefined;
  readonly rebuild: ((environment: string) => void) | undefined;
  readonly remove: ((environment: string) => void) | undefined;
}

//
// Controller.
//

const NOTHING: EnvironmentWorkController = {
  workOf: () => undefined,
  canRebuild: () => false,
  homeSizeOf: () => undefined,
  download: undefined,
  restart: undefined,
  rebuild: undefined,
  remove: undefined,
};

export const useEnvironmentWork = controller(
  function useEnvironmentWork(): EnvironmentWorkController {
    return NOTHING;
  },
);
