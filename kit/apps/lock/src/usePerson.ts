// Whose password the field takes. On a person's own locked screen it is they, by the name that the accounts
// service writes for them; what was last read holds while it cannot be read. At the sign-in screen it is who
// is chosen there, and all of it comes from the compositor: that service is not read there.
import { useRef } from "react";
import { controller } from "@rouge-kit/react";
import { personColor } from "@rouge-kit/lock-look";
import { accounts, useSystemValue, type OwnAccount } from "@rouge-kit/system";
import { nameOf, type SignIn, type SignInPerson } from "./lockLine.ts";

//
// Types.
//

export interface LockedPerson extends SignInPerson {
  /** Their picture's, and the background's: `#rrggbb`. */
  readonly color: string;
}

export interface PersonController {
  /** Undefined: nobody is chosen at the sign-in screen. */
  readonly person: LockedPerson | undefined;
}

//
// Controller.
//

/** `signIn`: undefined on a person's own locked screen. */
export const usePerson = controller(function usePerson(signIn: SignIn | undefined): PersonController {
  const list = useSystemValue(signIn ? undefined : accounts.list);
  const own = useRef<OwnAccount>(undefined);
  if (list.kind === "value") {
    own.current = list.value.own;
  }

  const user = own.current?.signInName ?? process.env.USER ?? "";
  const person = signIn ? signIn.people.find(p => p.user === signIn.chosen)
    : { user, name: nameOf(own.current?.displayName, user), isNameShared: false, isSignedIn: true, isSigningOut: false, hasUnsaved: false };

  return { person: person && { ...person, color: personColor(person.user) } };
});
