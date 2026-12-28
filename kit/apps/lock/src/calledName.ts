// What a person is called at the sign-in screen: where two have one name, the sign-in name tells them apart.
import { t } from "@rouge-kit/intl";
import type { SignInPerson } from "./lockLine.ts";

export const calledName = ({ user, name, isNameShared }: SignInPerson): string =>
  isNameShared ? t.string({ note: "Two people have the same name: their sign-in name follows it" })`${name} (${user})` : name;
