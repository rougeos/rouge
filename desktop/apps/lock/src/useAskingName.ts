// The name of the app that asks whether it is the person (T2530), by its id, from what the system says is
// installed (`apps.names`): undefined for none, and while that is not read.
import { controller } from "@rouge-kit/react";
import { apps, useSystemValue } from "@rouge-kit/system";

//
// Types.
//

export interface AskingNameController {
  readonly name: string | undefined;
  /** What there is to know of it is read: without a name, the app gives none. */
  readonly isRead: boolean;
}

//
// Controller.
//

export const useAskingName = controller(function useAskingName(id: string | undefined): AskingNameController {
  const installed = useSystemValue(apps.names);
  const name = id === undefined || installed.kind !== "value" ? undefined : installed.value.names.get(id);
  return { name, isRead: name !== undefined || (installed.kind === "value" && installed.value.isWhole) };
});
