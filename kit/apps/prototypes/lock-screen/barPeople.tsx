// The people of the lock screen's layout D (T232, a trial asked for on T205; T310): small pictures
// to the left of the bar at the top right, everyone in order, the chosen person among them. Each
// sits in a thin ring, gray, and the accent's color around the chosen one, so that the pictures
// read at the bar's height and the chosen person is found at a glance. Up to five are shown; beyond
// five, four (the chosen person always among them) and a "+n" menu that lists the rest by name,
// its button a circle as large as a ringed picture (T310).
// Each picture is a button named by the person (and the session), which makes them the person in
// the middle; like the row's tiles they take no keyboard focus (Left and Right in the field choose,
// through everyone in order), while the "+n" menu is a control of the bar and does. Nothing
// changes on hover; a press is not animated.
import { useContext, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Menu, Pressable, Row } from "@rouge-kit/components";
import { Avatar, Frost } from "@rouge-kit/lock-look";
import { AVATAR } from "./metrics.ts";
import type { LockUser } from "./users.ts";
import { strings } from "./strings.ts";

//
// Constants.
//

/** How many pictures the bar holds before the rest go into the "+n" menu. */
const SHOWN = 5;

//
// Props.
//

interface BarPeopleProps {
  readonly users: readonly LockUser[];
  /** The person in the middle, ringed in the accent's color. */
  readonly chosen: number;
  readonly onChoose: (index: number) => void;
}

interface BarPersonProps {
  readonly user: LockUser;
  readonly isChosen: boolean;
  readonly onPress: () => void;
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

// The "+n" menu's button: a ringed circle as large as a picture's, on the bar's material.
const More = tiwi(Pressable)`
  flex
  items-center
  justify-center
  w-8
  h-8
  rounded-full
  border-2
  border-white/35
  bg-material

  ${{
    frosted: "backdrop-material",
  }}
`;

const MoreText = tiwi.text`
  text-[11px]
  leading-[14px]
  font-semibold
  text-primary
`;

//
// Component.
//

const BarPerson: FC<BarPersonProps> = props => {
  const { user, isChosen, onPress } = props;

  return (
    <Person label={strings.userLabel(user.name, user.isSignedIn)} isSelected={isChosen} isFocusable={false} testID={`lock-other-${user.id}`} $chosen={isChosen ? "yes" : "no"} onPress={onPress}>
      <Avatar name={user.name} color={user.color} size={AVATAR.bar} />
    </Person>
  );
};

export const BarPeople: FC<BarPeopleProps> = props => {
  const { users, chosen, onChoose } = props;
  const isFrosted = useContext(Frost);
  const all = users.map((u, i) => ({ u, i }));
  // Beyond five: the first four, or the first three and the chosen person when they are further.
  const shown = all.length <= SHOWN ? all : chosen < SHOWN - 1 ? all.slice(0, SHOWN - 1) : [...all.slice(0, SHOWN - 2), all[chosen]!];
  const rest = all.filter(o => !shown.includes(o));

  if (all.length <= 1) {
    return null;
  }
  return (
    <Layout role="group" aria-label={strings.people} testID="lock-others">
      {shown.map(o => <BarPerson key={o.u.id} user={o.u} isChosen={o.i === chosen} onPress={() => onChoose(o.i)} />)}
      {rest.length > 0 ? (
        <Menu
          label={strings.otherPeople}
          align="end"
          entries={rest.map(o => ({ value: String(o.i), label: strings.userLabel(o.u.name, o.u.isSignedIn) }))}
          testID="lock-others-more"
          trigger={<More $frosted={isFrosted} label={strings.morePeople(rest.length)}><MoreText role="none">{`+${rest.length}`}</MoreText></More>}
          onAction={v => onChoose(Number(v))}
        />
      ) : null}
    </Layout>
  );
};
