// What a person is called at the sign-in screen: where two have one name, the sign-in name tells them apart.
import { t } from "@rouge-kit/intl";
import type { SignInPerson } from "./lockLine.ts";

/** The name in one text, as assistive technology has it. */
export const calledName = ({ user, name, isNameShared }: SignInPerson): string =>
  isNameShared ? t.string({ note: "Two people have the same name: their sign-in name follows it" })`${name} (${user})` : name;

/** What stands beside the drawn name, which is cut where it is long; undefined: nothing. */
export const besideName = ({ user, isNameShared }: SignInPerson): string | undefined =>
  isNameShared ? t.string({ note: "Two people have the same name: their sign-in name stands after it" })`(${user})` : undefined;
