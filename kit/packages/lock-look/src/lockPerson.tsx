// The person the field is for, drawn large over it (T205): the picture and the name, with a line
// under it if there is something to say. Not a control: the field's name says whose password it
// takes, so this is hidden from assistive technology, but for the name where there is no field.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import { Avatar, type AvatarMeasure } from "./avatar.tsx";

//
// Props.
//

interface LockPersonProps {
  /** The full name, which has the picture's letters. */
  readonly name: string;
  /** What stands under the picture, where that is more than the name: what tells two of one name apart. */
  readonly called?: string;
  /** The picture's, `#rrggbb`. */
  readonly color: string;
  readonly size: AvatarMeasure;
  /** Under the name. The settled screen says it under the field instead (lockPrompt.tsx). */
  readonly note?: Text;
  /** There is no field to say who it is: assistive technology has the name. */
  readonly isNameSaid?: boolean;
}

//
// Style.
//

const Layout = tiwi(Column)`
  items-center
  gap-3
`;

// On one line, however long: the field is right under it.
const Name = tiwi.text`
  max-w-[480px]
  truncate-fade
  text-[22px]
  leading-[26px]
  font-semibold
  text-white
`;

const Note = tiwi.text`
  text-sm
  text-white/70
`;

//
// Component.
//

export const LockPerson: FC<LockPersonProps> = props => {
  const { name, called = name, color, size, note, isNameSaid } = props;

  return (
    <Layout role="none" testID="lock-chosen">
      <Avatar name={name} color={color} size={size} />
      <Name role={isNameSaid ? undefined : "none"}>{called}</Name>
      {note ? <Note role="none">{note}</Note> : null}
    </Layout>
  );
};
