// The name of the app that asks whether it is the person (T2530), by its id, from what the system says is
// installed (`apps.names`): undefined for none, and until that is known.
import { controller } from "@rouge-kit/react";
import { apps, useSystemValue } from "@rouge-kit/system";

//
// Types.
//

export interface AskingNameController {
  readonly name: string | undefined;
}

//
// Controller.
//

export const useAskingName = controller(function useAskingName(id: string | undefined): AskingNameController {
  const installed = useSystemValue(apps.names);
  return { name: id === undefined || installed.kind !== "value" ? undefined : installed.value.names.get(id) };
});
