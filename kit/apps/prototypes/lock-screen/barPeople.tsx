// The people of the lock screen's layout D (T232, a trial asked for on T205; T310): the pictures beside
// the bar at the top right (LockPeople), and a "+n" menu that lists those beyond them by name, its button a
// circle as large as a ringed picture (T310). The menu is a control of the bar and takes the keyboard's
// focus; the pictures do not.
import { useContext, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Menu, Pressable } from "@rouge-kit/components";
import { Frost, LockPeople } from "@rouge-kit/lock-look";
import type { LockUser } from "./users.ts";
import { strings } from "./strings.ts";

//
// Props.
//

interface BarPeopleProps {
  readonly users: readonly LockUser[];
  /** The person in the middle, ringed in the accent's color. */
  readonly chosen: number;
  readonly onChoose: (index: number) => void;
}

//
// Style.
//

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

export const BarPeople: FC<BarPeopleProps> = props => {
  const { users, chosen, onChoose } = props;
  const isFrosted = useContext(Frost);
  const indexOf = (id: string) => users.findIndex(u => u.id === id);
  const entryOf = (id: string) => {
    const { name, color, isSignedIn } = users[indexOf(id)]!;
    return { name, color, label: strings.userLabel(name, isSignedIn) };
  };

  return (
    <LockPeople
      label={strings.people}
      people={users.map(u => u.id)}
      entryOf={entryOf}
      chosen={users[chosen]?.id}
      more={rest => (
        <Menu
          label={strings.otherPeople}
          align="end"
          entries={rest.map(id => ({ value: String(indexOf(id)), label: entryOf(id).label }))}
          testID="lock-others-more"
          trigger={<More $frosted={isFrosted} label={strings.morePeople(rest.length)}><MoreText role="none">{`+${rest.length}`}</MoreText></More>}
          onAction={v => onChoose(Number(v))}
        />
      )}
      onChoose={id => onChoose(indexOf(id))}
    />
  );
};
