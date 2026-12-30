// The moment, for a sentence that says when something was.
import { controller } from "@rouge-kit/react";

//
// Types.
//

export interface NowController {
  /** As of each drawing: nothing is drawn anew for it. */
  readonly now: Date;
}

//
// Controller.
//

export const useNow = controller(function useNow(): NowController {
  return { now: new Date() };
});
