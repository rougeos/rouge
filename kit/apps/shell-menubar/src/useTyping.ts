// The ways the person types, from the compositor's feed (T1922; @rouge-kit/shell-feed): the
// controller of the bar's item for them (kit/docs/app-structure.md).
import { controller } from "@rouge-kit/react";
import { useEffect, useState } from "react";
import { askForTyping, watchTyping, type TypingMethod, type TypingState } from "@rouge-kit/shell-feed";

//
// Types.
//

export type { TypingMethod, TypingState } from "@rouge-kit/shell-feed";

export interface TypingController {
  /** Undefined for a person with one way to type, and where the bar cannot know. */
  readonly typing: TypingState | undefined;
  readonly choose: (method: TypingMethod) => void;
}

//
// Controller.
//

export const useTyping = controller(function useTyping(): TypingController {
  const [typing, setTyping] = useState<TypingState | undefined>(undefined);

  useEffect(() => {
    const watch = watchTyping(setTyping);
    setTyping(watch.now);
    return watch.stop;
  }, []);

  return { typing, choose: askForTyping };
});
