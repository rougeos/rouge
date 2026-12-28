// Whose session is locked: the name as the accounts service writes it for them, and the color of their
// picture. What was last read holds while it cannot be read.
import { useRef } from "react";
import { controller } from "@rouge-kit/react";
import { personColor } from "@rouge-kit/lock-look";
import { accounts, useSystemValue, type OwnAccount } from "@rouge-kit/system";

//
// Types.
//

export interface PersonController {
  readonly name: string;
  /** `#rrggbb`. */
  readonly color: string;
}

//
// Controller.
//

export const usePerson = controller(function usePerson(): PersonController {
  const list = useSystemValue(accounts.list);
  const own = useRef<OwnAccount>(undefined);
  if (list.kind === "value") {
    own.current = list.value.own;
  }

  return {
    name: own.current?.displayName ?? own.current?.signInName ?? process.env.USER ?? "",
    color: personColor(own.current?.id ?? ""),
  };
});
