// Where the password is asked for (T205): the field and one line under it that says the state: being
// checked, refused, a wait, Caps Lock on. The line is a status, so a screen reader hears a refusal
// when it appears; it keeps its height when empty, so nothing moves. The field is given: this holds
// no password and hears no key.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { arrowBigUpDash } from "@rouge-kit/icons";
import { Column, Icon, Row } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";

//
// Props.
//

interface LockPromptProps {
  /** Undefined: nothing to say, and the note shows. */
  readonly message: Text | undefined;
  /** The message is that Caps Lock is on: its sign stands before it. */
  readonly isCapsLock?: boolean;
  /** A quiet line in the message's place ("Signed in"). */
  readonly note?: Text;
  /** The note appears and leaves with a blur fade (once a person has been chosen). */
  readonly isNoteFading?: boolean;
  /** At 1% (as good as not drawn) but focused: the screen at rest, where a key brings it. Not 0:
   *  the renderer leaves a field drawn at 0 out of the focus, and the key would go nowhere. */
  readonly isHidden?: boolean;
  /** The field; undefined: there is none now, and its place stays empty. */
  readonly children: ReactNode;
}

//
// Style.
//

const Layout = tiwi(Column)`
  w-[248px]
  items-center
  gap-2

  ${{
    hidden: `opacity-[0.01]`,
  }}
`;

// As tall as the field, which may be missing: the line under it stays where it is.
const FieldRow = tiwi(Row)`
  w-full
  h-7
  items-center
`;

// As wide as the field, its content centered: the line's box never moves when its content comes or
// goes, so a leaving note fades where it stood (T310; a row as wide as its content re-centered
// as the note left, and the leaving note, drawn in its row, slid with it).
const Message = tiwi(Row)`
  w-full
  h-5
  items-center
  justify-center
  gap-1.5
  text-white
`;

const MessageText = tiwi.text`
  text-xs
  font-medium
  text-white
`;

const Note = tiwi.text`
  text-sm
  text-white/70

  ${{
    fades: `
      enter-fade
      exit-fade
      blur-fade
      duration-300
      ease-out
    `,
  }}
`;

//
// Component.
//

export const LockPrompt: FC<LockPromptProps> = props => {
  const { message, isCapsLock, note, isNoteFading, isHidden, children } = props;

  return (
    <Layout role="none" testID="lock-secret" $hidden={isHidden}>
      <FieldRow role="none">{children}</FieldRow>
      <Message role="status" aria-label={message ?? ""} testID="lock-message">
        {message && isCapsLock ? <Icon icon={arrowBigUpDash} size={14} stroke={2} /> : null}
        {!message && note ? <Note role="none" $fades={isNoteFading}>{note}</Note> : <MessageText role="none">{message ?? ""}</MessageText>}
      </Message>
    </Layout>
  );
};
