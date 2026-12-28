// Everyone who has an account, beside the lock screen's bar (T232, T310): small pictures in order, the
// chosen person among them. Each sits in a thin ring, gray, and the accent's color around the chosen
// one, so that the pictures read at the bar's height and the chosen person is found at a glance. Up to
// five are shown; beyond five, four (the chosen person always among them) and what the caller draws for
// the rest. With one person, who is chosen, there is nobody else to choose, and nothing is drawn.
//
// Each picture is a button named by the person, which chooses them. They take no keyboard focus: Left and
// Right in the field choose, through everyone in order. Nothing changes on hover; a press is not animated.
import type { FC, ReactNode } from "react";
import { Pressable, Row } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Avatar } from "./avatar.tsx";

//
// Types.
//

export interface LockPeopleEntry {
  readonly id: string;
  readonly name: string;
  /** `#rrggbb`. */
  readonly color: string;
  /** The button's name: the person's, and that they are signed in. */
  readonly label: Text;
}

//
// Constants.
//

/** How many pictures there are at most. */
const SHOWN = 5;
const AVATAR = { d: 24, text: 10, line: 12 } as const;

//
// Props.
//

interface LockPeopleProps {
  readonly label: Text;
  readonly people: readonly LockPeopleEntry[];
  /** The id of the person ringed in the accent's color. Undefined: nobody is chosen. */
  readonly chosen: string | undefined;
  /** Draws what stands for those who have no picture here, 32 pt tall as the pictures are. */
  readonly more: (rest: readonly LockPeopleEntry[]) => ReactNode;
  readonly onChoose: (id: string) => void;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  gap-1.5
`;

// 32 pt, the bar's height: a 2 pt ring, 2 pt of space, a 24 pt picture.
const Person = tiwi(Pressable)`
  flex
  items-center
  justify-center
  w-8
  h-8
  rounded-full
  border-2

  ${{
    chosen: {
      yes: `border-accent`,
      no: `border-white/35`,
    },
  }}
`;

//
// Component.
//

export const LockPeople: FC<LockPeopleProps> = props => {
  const { label, people, chosen, more, onChoose } = props;
  const at = people.findIndex(p => p.id === chosen);
  // Beyond five: the first four, or the first three and the chosen person when they are further.
  const shown = people.length <= SHOWN ? people : at < SHOWN - 1 ? people.slice(0, SHOWN - 1) : [...people.slice(0, SHOWN - 2), people[at]!];
  const rest = people.filter(p => !shown.includes(p));

  if (people.length === 0 || (people.length === 1 && at === 0)) {
    return undefined;
  }
  return (
    <Layout takesPointer role="group" aria-label={label} testID="lock-others">
      {shown.map(p => (
        <Person key={p.id} label={p.label} isSelected={p.id === chosen} isFocusable={false} testID={`lock-other-${p.id}`} $chosen={p.id === chosen ? "yes" : "no"} onPress={() => onChoose(p.id)}>
          <Avatar name={p.name} color={p.color} size={AVATAR} />
        </Person>
      ))}
      {rest.length > 0 ? more(rest) : undefined}
    </Layout>
  );
};
