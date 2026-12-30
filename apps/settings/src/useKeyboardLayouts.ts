import { controller } from "@rouge-kit/react";
import { computer, keyboardLayouts, useSystemValue, type Accounts, type AddedMethod, type KeyboardLayout } from "@rouge-kit/system";

//
// Types.
//

export interface KeyboardLayoutsController {
  /** The account's own: the computer's, for a person who has chosen none. Undefined is not known. */
  readonly own: Pick<KeyboardLayout, "layout" | "variant"> | undefined;
  /** Undefined is not known, or there is no list of them. */
  readonly layouts: readonly KeyboardLayout[] | undefined;
  readonly available: readonly KeyboardLayout[] | undefined;
}

//
// Controller.
//

export const useKeyboardLayouts = controller(function useKeyboardLayouts(
  accounts: Accounts,
  methods: readonly AddedMethod[] | undefined,
): KeyboardLayoutsController {
  const people = useSystemValue(accounts.list);
  const computers = useSystemValue(computer.keyboard);
  const layouts = useSystemValue(keyboardLayouts);
  const inForce = computers.kind === "value" ? computers.value.inForce : undefined;

  const own = people.kind === "value" ? people.value.own.keyboard ?? inForce : undefined;
  // The first layout in the account's list is already in use. Wait until it is known before offering more.
  const layout = own?.layout.split(",")[0];
  const variant = own?.variant.split(",")[0];
  const available = layout && methods && layouts.kind === "value" ? layouts.value.filter(one =>
    !(one.layout === layout && one.variant === variant)
    && !methods.some(method => "layout" in method && method.layout === one.layout && (method.variant ?? "") === one.variant)
  ) : undefined;

  return { own, layouts: layouts.kind === "value" ? layouts.value : undefined, available };
});
