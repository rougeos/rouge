// What is said of a password that counts no more, as of the moment it is drawn.
import { controller } from "@rouge-kit/react";
import type { Text } from "@rouge-kit/intl";
import { changedPasswordMessage } from "./changedPassword.ts";
import type { PasswordSet } from "./lockLine.ts";

//
// Types.
//

export interface ChangedPasswordController {
  /** Undefined: nothing was said of another password. */
  readonly changed: Text | undefined;
}

//
// Controller.
//

export const useChangedPassword = controller(function useChangedPassword(set: PasswordSet | undefined): ChangedPasswordController {
  return { changed: set && changedPasswordMessage(set, new Date()) };
});
