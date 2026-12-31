// Putting a text of the task on the clipboard: a code block's controller of its Copy button
// (kit/docs/app-structure.md). "Copied" is said only once the clipboard has taken the text, and
// for as long as the library's other Copy buttons say it (COPIED_MS).
import { useCallback, useEffect, useState } from "react";
import { controller, native } from "@rouge-kit/react";
import { COPIED_MS } from "@rouge-kit/components";

//
// Types.
//

export interface CopyTextController {
  readonly isCopied: boolean;
  readonly copy: (text: string) => void;
}

//
// Controller.
//

export const useCopyText = controller(function useCopyText(): CopyTextController {
  // An object for each copy, so that the time starts again with each.
  const [last, setLast] = useState<object | undefined>(undefined);

  useEffect(() => {
    if (!last) return;
    const timer = setTimeout(() => setLast(undefined), COPIED_MS);
    return () => clearTimeout(timer);
  }, [last]);

  const copy = useCallback((text: string) => {
    void native.copy(text).then((isTaken) => isTaken && setLast({}));
  }, []);

  return { isCopied: last !== undefined, copy };
});
