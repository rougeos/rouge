// The keys of the question before a restart or a shutdown (T2219), which the compositor has and says: Tab and the
// arrows go from one of its two buttons to the other, and Return presses the one they are on. Escape is the
// compositor's own.
import { useLayoutEffect, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import { answer, watchKeys } from "./lockLine.ts";

//
// Types.
//

export interface LeaveKeysController {
  /** The button that a key has gone to; undefined until one has, and Return is yes. */
  readonly choice: "yes" | "no" | undefined;
  readonly answer: (isYes: boolean) => void;
}

//
// Controller.
//

export const useLeaveKeys = controller(function useLeaveKeys(isAsking: boolean): LeaveKeysController {
  const [choice, setChoice] = useState<"yes" | "no">();
  const latest = useRef(choice);

  // In place as the question is drawn: from then on it is sent the keys.
  useLayoutEffect(() => {
    if (!isAsking) {
      return undefined;
    }
    const choose = (next: "yes" | "no" | undefined) => {
      latest.current = next;
      setChoice(next);
    };
    choose(undefined);
    return watchKeys(key => {
      if (key === "return") {
        answer(latest.current !== "no");
      } else if (key !== "menuClosed" && key !== "barClosed") {
        choose(latest.current === "no" ? "yes" : "no");
      }
    });
  }, [isAsking]);

  return { choice, answer };
});
