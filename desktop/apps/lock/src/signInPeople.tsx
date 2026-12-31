// Everyone who can sign in, beside the sign-in screen's bar. A press on one says who it was, and the
// compositor chooses (lockLine.ts).
import type { FC } from "react";
import { plural, t } from "@rouge-kit/intl";
import { LockPeople, personColor } from "@rouge-kit/lock-look";
import { tiwi } from "@rouge-kit/style";
import { calledName } from "./calledName.ts";
import type { SignIn } from "./lockLine.ts";

//
// Props.
//

interface SignInPeopleProps {
  readonly signIn: SignIn;
  /** By the sign-in name. */
  readonly onChoose: (user: string) => void;
}

//
// Style.
//

// No ring and no ground: it is not to look like something to press.
const More = tiwi.text`
  px-1
  text-xs
  font-semibold
  text-white/70
`;

//
// Component.
//

export const SignInPeople: FC<SignInPeopleProps> = props => {
  const { signIn, onChoose } = props;
  const entryOf = (user: string) => {
    const person = signIn.people.find(p => p.user === user)!;
    const name = calledName(person);
    return { name: person.name, color: personColor(user), label: person.isSignedIn ? t`${name}, signed in` : name };
  };

  // The rest is a sign until this program can have a menu (T2219): Left and Right reach everybody, and the
  // chosen one is always among the pictures.
  return (
    <LockPeople
      label={t`People`}
      people={signIn.people.map(p => p.user)}
      entryOf={entryOf}
      chosen={signIn.chosen}
      more={({ length: count }) => (
        <More aria-label={t`${plural(count, { one: "# more person", other: "# more people" })}`} testID="lock-others-more">{`+${count}`}</More>
      )}
      onChoose={onChoose}
    />
  );
};
