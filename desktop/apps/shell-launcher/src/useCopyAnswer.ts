// Copying the answer to a sum or a conversion: the launcher's controller of that
// (kit/docs/app-structure.md).
//
// "Copied" is said only once the clipboard has taken the text, and for 1.5 s, the time starting again
// with each copy (kit/design/components.md, "Copy pattern").
import { useCallback, useEffect, useState } from "react";
import { controller, native } from "@rouge-kit/react";
import type { Answer } from "./sums.ts";

//
// Types.
//

export interface CopyAnswerController {
  /** The answer that the panel says it has copied. */
  readonly copied: Answer | undefined;
  readonly copy: (answer: Answer) => void;
}

//
// Constants.
//

const SAID_MS = 1500;

//
// Controller.
//

export const useCopyAnswer = controller(function useCopyAnswer(): CopyAnswerController {
  // An object for each copy, so that the time starts again with each.
  const [last, setLast] = useState<{ readonly answer: Answer } | undefined>(undefined);

  useEffect(() => {
    if (!last) {
      return;
    }
    const timer = setTimeout(() => setLast(undefined), SAID_MS);
    return () => clearTimeout(timer);
  }, [last]);

  const copy = useCallback((answer: Answer) => {
    void native.copy(answer.copied).then(isTaken => isTaken && setLast({ answer }));
  }, []);

  return { copied: last?.answer, copy };
});
