// The password's field where the compositor takes the password, on the locked and the sign-in screen
// (lockField.tsx) and at a question over the desktop (T2380): the library's own field, with as many dots as it is
// told. It has no keyboard and knows no letter: whoever draws it has only the count.
//
// The dots are drawn alone. What the field says of itself is that it is one for a password, and whose.
//
// No caret: on a locked screen one that blinks would wake the computer twice a second, all night.
import { useContext, type FC, type ReactNode } from "react";
import { Preview, TextInput, useMetrics, type ControlSize } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { FieldLook } from "./fieldLook.ts";
import { LookField } from "./lookField.tsx";

//
// Props.
//

interface SecretFieldProps {
  /** Whose password it is: "Password for Ada". */
  readonly label: Text;
  readonly placeholder: Text;
  readonly size: ControlSize;
  /** How many characters are typed. */
  readonly typed: number;
  /** Return and Tab are the field's, and not a button's beside it: it is drawn with the focus. */
  readonly hasKeys: boolean;
  readonly isInvalid: boolean;
  /** Nothing can be typed now. */
  readonly isClosed: boolean;
  /** A control inside the field, at its end. */
  readonly trailing?: ReactNode;
  readonly testID: string;
}

//
// Style.
//

const Layout = tiwi.view`
  relative
  w-full
`;

const Dots = tiwi.text`
  absolute
  text-primary-solid

  ${{
    white: `text-white`,
  }}
`;

//
// Component.
//

export const SecretField: FC<SecretFieldProps> = props => {
  const { label, placeholder, size, typed, hasKeys, isInvalid, isClosed, trailing, testID } = props;
  const { height, line, lower, pad, text } = useMetrics(size);
  const look = useContext(FieldLook);
  const isWhite = look.kind !== "today" && look.kind !== "material";

  // `Preview`: the field may be shown focused, and has no focus. `abs`: start, top, end, bottom; the dots stand
  // where the field has its text.
  return (
    <Layout role="none">
      {look.kind !== "today" ? (
        <LookField look={look} placeholder={typed > 0 ? undefined : placeholder} size={size} typed={typed} isInvalid={isInvalid} isClosed={isClosed} trailing={trailing} />
      ) : <Preview>
        <TextInput
          label={label}
          value=""
          placeholder={typed > 0 || look.isBlank ? undefined : placeholder}
          size={size}
          isSecure
          isInvalid={isInvalid}
          isDisabled={isClosed}
          forceState={hasKeys && !isClosed ? ["focus"] : undefined}
          trailing={trailing}
          testID={testID}
        />
      </Preview>}
      {typed > 0 && !look.isBlank ? (
        <Dots role="none" $white={isWhite} style={{ size: text, lh: line, abs: [pad, (height - line) / 2 + lower, pad, null] }}>{"•".repeat(typed)}</Dots>
      ) : undefined}
    </Layout>
  );
};
