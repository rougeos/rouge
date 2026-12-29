// The keyboard layouts that there are, by their names, and the account's own, which its locked screen begins with (T2485).
import { controller } from "@rouge-kit/react";
import { accounts, computer, keyboardLayouts, useSystemValue, type KeyboardLayout } from "@rouge-kit/system";

//
// Types.
//

export interface KeyboardLayoutsController {
  /** The account's own: the computer's, for a person who has chosen none. Undefined is not known. */
  readonly own: Pick<KeyboardLayout, "layout" | "variant"> | undefined;
  /** Undefined is not known, or there is no list of them. */
  readonly layouts: readonly KeyboardLayout[] | undefined;
}

//
// Controller.
//

export const useKeyboardLayouts = controller(function useKeyboardLayouts(): KeyboardLayoutsController {
  const people = useSystemValue(accounts.list);
  const computers = useSystemValue(computer.keyboard);
  const layouts = useSystemValue(keyboardLayouts);
  const inForce = computers.kind === "value" ? computers.value.inForce : undefined;

  return {
    own: people.kind === "value" ? people.value.own.keyboard ?? inForce : undefined,
    layouts: layouts.kind === "value" ? layouts.value : undefined,
  };
});
