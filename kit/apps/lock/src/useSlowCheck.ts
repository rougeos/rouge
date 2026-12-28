// Whether the check of a password takes longer than one usually does, so that the screen can say it.
import { useEffect, useState } from "react";
import { controller } from "@rouge-kit/react";

//
// Types.
//

export interface SlowCheckController {
  readonly isSlow: boolean;
}

//
// Constants.
//

const USUAL_MS = 5000;

//
// Controller.
//

export const useSlowCheck = controller(function useSlowCheck(isChecking: boolean): SlowCheckController {
  const [isSlow, setIsSlow] = useState(false);

  useEffect(() => {
    if (!isChecking) {
      return undefined;
    }
    const timer = setTimeout(() => setIsSlow(true), USUAL_MS);
    return () => {
      clearTimeout(timer);
      setIsSlow(false);
    };
  }, [isChecking]);

  return { isSlow };
});
