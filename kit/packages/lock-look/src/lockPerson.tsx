// The person the field is for, drawn large over it (T205): the picture and the name, with a line
// under it if there is something to say. Not a control: the field's name says whose password it
// takes, so this is hidden from assistive technology, but for the name where there is no field.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Column, Row } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import type { ImageSource } from "@rouge-kit/react";
import { Avatar, type AvatarMeasure } from "./avatar.tsx";

//
// Props.
//

interface LockPersonProps {
  readonly name: string;
  /** What tells them from another of the same name ("(tom2)"): beside the name, and never cut. */
  readonly beside?: string;
  /** The picture's, `#rrggbb`. */
  readonly color: string;
  readonly size: AvatarMeasure;
  /** Their own picture; their initials stand without one. */
  readonly picture?: ImageSource;
  /** Under the name. The settled screen says it under the field instead (lockPrompt.tsx). */
  readonly note?: Text;
  /** The name as assistive technology has it, where there is no field to say who it is. */
  readonly label?: string;
}

//
// Style.
//

const Layout = tiwi(Column)`
  items-center
  gap-3
`;

// On one line, however long: the field is right under it.
const NameLine = tiwi(Row)`
  max-w-[480px]
  gap-1.5
`;

const Name = tiwi.text`
  min-w-0
  shrink
  truncate-fade
  text-[22px]
  leading-[26px]
  font-semibold
  text-white
`;

const Beside = tiwi(Name)`
  shrink-0
`;

const Note = tiwi.text`
  text-sm
  text-white/70
`;

//
// Component.
//

export const LockPerson: FC<LockPersonProps> = props => {
  const { name, beside, color, size, picture, note, label } = props;

  return (
    <Layout role="none" testID="lock-chosen">
      <Avatar name={name} color={color} size={size} picture={picture} isOnWallpaper />
      <NameLine role={label === undefined ? "none" : "group"} aria-label={label}>
        <Name role="none">{name}</Name>
        {beside === undefined ? null : <Beside role="none" testID="lock-chosen-beside">{beside}</Beside>}
      </NameLine>
      {note ? <Note role="none">{note}</Note> : null}
    </Layout>
  );
};
