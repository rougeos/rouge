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
import { GlassLook } from "./glassLook.ts";
import { LockGlass } from "./lockGlass.tsx";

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
`;

// The text cursor over the field (T2741). On top of the input, as the surfaces this field is on let the
// pointer through but at what takes it. A press stops here (`isFloatingPanel`): on the input it would
// give it a caret.
const Beam = tiwi.view`
  absolute
  cursor-text
`;

//
// Component.
//

export const SecretField: FC<SecretFieldProps> = props => {
  const { label, placeholder, size, typed, hasKeys, isInvalid, isClosed, trailing, testID } = props;
  const { height, line, lower, pad, text } = useMetrics(size);
  const glass = useContext(GlassLook);
  // The button at the field's end keeps its own pointer.
  const end = trailing ? height : 0;

  // `Preview`: the field may be shown focused, and has no focus. `abs`: start, top, end, bottom; the dots stand
  // where the field has its text.
  return (
    <Layout role="none" appearance={glass && "dark"}>
      <LockGlass isField isFocused={hasKeys && !isClosed} />
      <Preview>
        <TextInput
          label={label}
          value=""
          placeholder={typed > 0 ? undefined : placeholder}
          size={size}
          variant={glass ? "glass" : undefined}
          isSecure
          isInvalid={isInvalid}
          isDisabled={isClosed}
          forceState={hasKeys && !isClosed ? ["focus"] : undefined}
          trailing={trailing}
          testID={testID}
        />
      </Preview>
      {typed > 0 ? (
        <Dots role="none" style={{ size: text, lh: line, abs: [pad, (height - line) / 2 + lower, pad, null] }}>{"•".repeat(typed)}</Dots>
      ) : undefined}
      {isClosed ? undefined : <Beam role="none" takesPointer isFloatingPanel style={{ abs: [0, 0, end, 0] }} />}
    </Layout>
  );
};
