// The lock screen's password field (T205): the library's secure text input, named for whose password
// it takes, with a button that submits at its end, over the line that says the state (LockPrompt):
// checking, refused, too many attempts (the field closed for a while, then opened again with the
// focus), or caps lock on. No shaking on a refusal: the line and the field's danger border say it.
import type { FC } from "react";
import { arrowRight } from "@rouge-kit/icons";
import { IconButton, TextInput } from "@rouge-kit/components";
import { LockPrompt } from "@rouge-kit/lock-look";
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
  /** Not drawn, but focused: the screen at rest, where a key brings it. */
  readonly isHidden?: boolean;
  readonly onChange: (text: string) => void;
  readonly onSubmit: () => void;
  readonly onCancel: () => void;
  /** Left or Right while the field is empty: the person before or after. */
  readonly onArrow: (key: "ArrowLeft" | "ArrowRight") => void;
}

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
    <LockPrompt message={message === "" ? undefined : message} isCapsLock={check === "idle"} note={note} isNoteFading={isNoteFading} isHidden={isHidden}>
      <TextInput
        label={strings.passwordFor(name)}
        value={value}
        placeholder={strings.password}
        size="large"
        isSecure
        isInvalid={check === "refused"}
        isDisabled={isClosed}
        forceState={["focus"]}
        shouldAutoFocus
        trailing={<IconButton label={strings.submit} icon={arrowRight} size="small" isRound isDisabled={isClosed || check === "checking" || value === ""} testID="lock-submit" onPress={onSubmit} />}
        testID="lock-field"
        onChange={onChange}
        onSubmit={onSubmit}
        onCancel={onCancel}
        onEmptyArrow={isClosed ? undefined : onArrow}
      />
    </LockPrompt>
  );
};
