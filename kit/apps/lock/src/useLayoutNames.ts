// The names of the keyboard layouts to choose from, in the screen's language (T2485): the compositor tells the English
// ones. Not read for a person with one layout, who has no menu of them.
import { controller } from "@rouge-kit/react";
import { keyboardLayouts, translatedLayout, useSystemValue } from "@rouge-kit/system";
import type { LockLayouts } from "./lockLine.ts";

//
// Types.
//

export interface LayoutNamesController {
  /** In the order they were given in. */
  readonly names: readonly string[];
}

//
// Controller.
//

export const useLayoutNames = controller(function useLayoutNames(layouts: LockLayouts | undefined): LayoutNamesController {
  const read = useSystemValue(layouts && keyboardLayouts);

  return { names: layouts?.names.map(name => translatedLayout(read, name)) ?? [] };
});
