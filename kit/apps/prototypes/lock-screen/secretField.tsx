// The lock screen's password field (T205): the library's secure text input, named for whose password
// it takes (the name is said twice: on the field, and on a group around it, because the renderer's
// secure field does not carry its name to assistive technology today; kit/design/lock-screen.md), with a button that submits at its end, and one line under it that says the state:
// checking, refused, too many attempts (the field closed for a while, then opened again with the
// focus), or caps lock on. The line is
// a status, so a screen reader hears a refusal when it appears; it keeps its height when empty, so
// nothing moves. No shaking on a refusal: the line and the field's danger border say it.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { arrowBigUpDash, arrowRight } from "@rouge-kit/icons";
import { Column, Icon, IconButton, Row, TextInput } from "@rouge-kit/components";
import { strings } from "./strings.ts";

//
// Types.
//

/** Where the check of what was typed stands. */
export type SecretCheck = "idle" | "checking" | "refused" | "locked";

//
// Props.
//

interface SecretFieldProps {
  readonly name: string;
  readonly value: string;
  readonly check: SecretCheck;
  /** Seconds before the field opens again, while `check` is `locked`. */
  readonly wait: number;
  readonly isCapsLockOn?: boolean;
  /** A quiet line in the message's place while there is nothing else to say ("Signed in"). */
  readonly note?: string;
  /** The note appears and leaves with a blur fade (once a person has been chosen: lockScreen.tsx). */
  readonly isNoteFading?: boolean;
  /** At 1% (as good as not drawn) but focused: the screen at rest, where a key brings it. Not 0:
   *  the renderer leaves a field drawn at 0 out of the focus, and the key would go nowhere. */
  readonly isHidden?: boolean;
  readonly onChange: (text: string) => void;
  readonly onSubmit: () => void;
  readonly onCancel: () => void;
  /** Left or Right while the field is empty: the person before or after. */
  readonly onArrow: (key: "ArrowLeft" | "ArrowRight") => void;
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

const FieldRow = tiwi(Row)`
  w-full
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

export const SecretField: FC<SecretFieldProps> = props => {
  const { name, value, check, wait, isCapsLockOn, note, isNoteFading, isHidden, onChange, onSubmit, onCancel, onArrow } = props;
  // Closed while too many attempts wait out their time. Not while checking: a disabled field loses
  // the focus, and the keys would then go nowhere when the check comes back.
  const isClosed = check === "locked";
  const message = check === "checking" ? strings.checking : check === "refused" ? strings.refused : check === "locked" ? strings.tooMany(wait) : isCapsLockOn ? strings.capsLock : "";

  return (
    <Layout role="none" testID="lock-secret" $hidden={isHidden}>
      <FieldRow role="group" aria-label={strings.passwordFor(name)} testID="lock-secret-group">
        <TextInput
          label={strings.passwordFor(name)}
          value={value}
          placeholder={strings.password}
          size="large"
          isSecure
          isInvalid={check === "refused"}
          isDisabled={isClosed}
          shouldAutoFocus
          trailing={<IconButton label={strings.submit} icon={arrowRight} size="small" isRound isDisabled={isClosed || check === "checking" || value === ""} testID="lock-submit" onPress={onSubmit} />}
          testID="lock-field"
          onChange={onChange}
          onSubmit={onSubmit}
          onCancel={onCancel}
          onEmptyArrow={isClosed ? undefined : onArrow}
        />
      </FieldRow>
      <Message role="status" aria-label={message} testID="lock-message">
        {message !== "" && check === "idle" ? <Icon icon={arrowBigUpDash} size={14} stroke={2} /> : null}
        {message === "" && note ? <Note role="none" $fades={isNoteFading}>{note}</Note> : <MessageText role="none">{message}</MessageText>}
      </Message>
    </Layout>
  );
};
