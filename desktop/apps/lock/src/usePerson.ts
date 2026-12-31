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
  /** On one's own locked screen: the computer is known to have another account. False until that is read. */
  readonly hasOtherAccount: boolean;
}

//
// Controller.
//

/** `signIn`: undefined on a person's own locked screen. */
export const usePerson = controller(function usePerson(signIn: SignIn | undefined): PersonController {
  const list = useSystemValue(signIn ? undefined : accounts.list);
  const own = useRef<OwnAccount>(undefined);
  const hasOther = useRef(false);
  if (list.kind === "value") {
    const { own: account, others } = list.value;
    own.current = account;
    // Only an administrator's list has everybody. Who is none is not alone: somebody is the administrator.
    // A list that says it may miss somebody, with nobody else in it, does not say that there is another.
    hasOther.current = !account.isAdministrator || others.length > 0;
  }

  const user = own.current?.signInName ?? process.env.USER ?? "";
  const person = signIn ? signIn.people.find(p => p.user === signIn.chosen)
    : { user, name: nameOf(own.current?.displayName, user), isNameShared: false, isSignedIn: true, isSigningOut: false, hasUnsaved: false };

  return { person: person && { ...person, color: personColor(person.user) }, hasOtherAccount: hasOther.current };
});
