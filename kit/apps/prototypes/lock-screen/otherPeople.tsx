// The other people of the lock screen's layout D (T232, a trial asked for on T205): small pictures
// at the start of the bar at the top right, the chosen person not among them (they are in the
// middle). Up to five are shown; beyond five, the first four and a "+n" menu that lists the rest by
// name. Each picture is a button named by the person (and the session), which makes them the person
// in the middle; like the row's tiles they take no keyboard focus (Left and Right in the field
// choose, through everyone in order), while the "+n" menu is a control of the bar and does. Nothing
// changes on hover; a press is not animated.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Button, Menu, Row, pressable, useForced } from "@rouge-kit/components";
import { Avatar } from "./avatar.tsx";
import type { LockUser } from "./users.ts";
import { strings } from "./strings.ts";

//
// Props.
//

interface OtherPeopleProps {
  readonly users: readonly LockUser[];
  /** The person in the middle, left out here. */
  readonly chosen: number;
  readonly onChoose: (index: number) => void;
}

interface OtherPersonProps {
  readonly user: LockUser;
  readonly onPress: () => void;
}

//
// Constants.
//

/** How many pictures the bar holds before the rest go into the "+n" menu. */
const SHOWN = 5;

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  gap-1
`;

const Person = tiwi.view`
  flex
  items-center
  justify-center
  rounded-full
`;

//
// Component.
//

const OtherPerson: FC<OtherPersonProps> = props => {
  const { user, onPress } = props;
  const forced = useForced(undefined);

  return (
    <Person {...pressable({ label: strings.userLabel(user.name, user.isSignedIn), onPress, testID: `lock-other-${user.id}` }, forced)} focusable={false}>
      <Avatar name={user.name} color={user.color} size="bar" />
    </Person>
  );
};

export const OtherPeople: FC<OtherPeopleProps> = props => {
  const { users, chosen, onChoose } = props;
  const others = users.map((u, i) => ({ u, i })).filter(o => o.i !== chosen);
  const shown = others.length > SHOWN ? others.slice(0, SHOWN - 1) : others;
  const rest = others.slice(shown.length);

  if (others.length === 0) {
    return null;
  }
  return (
    <Layout role="group" aria-label={strings.otherPeople} testID="lock-others">
      {shown.map(o => <OtherPerson key={o.u.id} user={o.u} onPress={() => onChoose(o.i)} />)}
      {rest.length > 0 ? (
        <Menu
          label={strings.otherPeople}
          align="end"
          entries={rest.map(o => ({ value: String(o.i), label: strings.userLabel(o.u.name, o.u.isSignedIn) }))}
          testID="lock-others-more"
          trigger={t => <Button isPill label={strings.morePeople(rest.length)} {...t}>{`+${rest.length}`}</Button>}
          onAction={v => onChoose(Number(v))}
        />
      ) : null}
    </Layout>
  );
};
