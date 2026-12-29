// The ways the person types, from the compositor's feed (T1922; @rouge-kit/shell-feed): the
// controller of the bar's item for them (kit/docs/app-structure.md).
import { controller } from "@rouge-kit/react";
import { useEffect, useState } from "react";
import { askForTyping, watchTyping, type TypingMethod, type TypingState } from "@rouge-kit/shell-feed";
import { keyboardLayouts, useSystemValue, type KeyboardLayout, type SystemValue } from "@rouge-kit/system";

//
// Types.
//

export type { TypingMethod, TypingState } from "@rouge-kit/shell-feed";

export interface TypingController {
  /** Undefined for a person with one way to type, and where the bar cannot know. A layout's name is in the
   *  bar's language. */
  readonly typing: TypingState | undefined;
  readonly choose: (method: TypingMethod) => void;
}

//
// Functions.
//

/** With a layout's name in the bar's language. The compositor tells the English one, and it stays where the
 *  list is not read or has no translation, so there always is a name. */
function named(method: TypingMethod, layouts: SystemValue<readonly KeyboardLayout[]>): TypingMethod {
  if (!("layout" in method) || layouts.kind !== "value") {
    return method;
  }
  return { ...method, name: layouts.value.find(one => one.englishName === method.name)?.name ?? method.name };
}

//
// Controller.
//

export const useTyping = controller(function useTyping(): TypingController {
  const [typing, setTyping] = useState<TypingState | undefined>(undefined);
  // (Not read for a person with one way to type, who has no menu.)
  const layouts = useSystemValue(typing === undefined ? undefined : keyboardLayouts);

  useEffect(() => {
    const watch = watchTyping(setTyping);
    setTyping(watch.now);
    return watch.stop;
  }, []);

  return { typing: typing && { ...typing, methods: typing.methods.map(method => named(method, layouts)) }, choose: askForTyping };
});
