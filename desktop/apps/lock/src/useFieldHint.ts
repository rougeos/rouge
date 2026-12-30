// Whether the locked screen says how its field comes. Not at once: a person's screen that was picked has none
// either until its first picture is seen, and there the field comes by itself.
import { useEffect, useState } from "react";
import { controller } from "@rouge-kit/react";

//
// Types.
//

export interface FieldHintController {
  readonly isShown: boolean;
}

//
// Constants.
//

const AFTER_MS = 1000;

//
// Controller.
//

/** `isWithout`: somebody sees the screen, and nothing brings its field but they. */
export const useFieldHint = controller(function useFieldHint(isWithout: boolean): FieldHintController {
  const [isShown, setIsShown] = useState(false);

  useEffect(() => {
    if (!isWithout) {
      return undefined;
    }
    const timer = setTimeout(() => setIsShown(true), AFTER_MS);
    return () => {
      clearTimeout(timer);
      setIsShown(false);
    };
  }, [isWithout]);

  return { isShown };
});
