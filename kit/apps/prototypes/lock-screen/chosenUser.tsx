// The person the field is for, drawn large over it (T205, candidates B and C): the picture and the
// name, and "Signed in" when a session of theirs is open. Not a control: the field's name says
// whose password it takes, so this is hidden from assistive technology.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "@rouge-kit/components";
import { Avatar } from "./avatar.tsx";
import type { AvatarSize } from "./metrics.ts";
import type { LockUser } from "./users.ts";
import { strings } from "./strings.ts";

//
// Props.
//

interface ChosenUserProps {
  readonly user: LockUser;
  readonly size: AvatarSize;
  /** "Signed in" under the name, when a session of theirs is open (layout D may put it under the
   *  field instead: lockScreen.tsx). */
  readonly isSessionShown: boolean;
}

//
// Style.
//

const Layout = tiwi(Column)`
  items-center
  gap-3
`;

const Name = tiwi.text`
  text-[22px]
  leading-[26px]
  font-semibold
  text-white
`;

const Session = tiwi.text`
  text-sm
  text-white/70
`;

//
// Component.
//

export const ChosenUser: FC<ChosenUserProps> = props => {
  const { user, size, isSessionShown } = props;

  return (
    <Layout role="none" testID="lock-chosen">
      <Avatar name={user.name} color={user.color} size={size} />
      <Name role="none">{user.name}</Name>
      {isSessionShown && user.isSignedIn ? <Session role="none">{strings.signedIn}</Session> : null}
    </Layout>
  );
};
