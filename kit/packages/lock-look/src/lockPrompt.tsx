// Where the password is asked for (T205): the field and one line under it that says the state: being
// checked, refused, a wait, Caps Lock on. A screen reader hears the line through whoever draws this
// (apps/lock, heard.tsx); it keeps its height when empty, so nothing moves. The field is given: this holds
// no password and hears no key.
import { Fragment, type FC, type ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { arrowBigUpDash } from "@rouge-kit/icons";
import { Column, Icon, Row } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import { useInk } from "./lockInk.ts";
import { LockShade } from "./lockShade.tsx";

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
  /** Whom the line is of. With another one the line before goes at once, and does not fade. */
  readonly whose?: string;
  /** The note appears and leaves with a blur fade (once a person has been chosen). */
  readonly isNoteFading?: boolean;
  /** At 1% (as good as not drawn) but focused: the screen at rest, where a key brings it. Not 0:
   *  the renderer leaves a field drawn at 0 out of the focus, and the key would go nowhere. */
  readonly isHidden?: boolean;
  /** The field, or what stands in its place; undefined: nothing does, and the place stays empty. */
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

const Message = tiwi(Column)`
  w-full
`;

// As wide as the field, its content centered: the line's box never moves when its content comes or
// goes, so a leaving note fades where it stood (T310; a row as wide as its content re-centered
// as the note left, and the leaving note, drawn in its row, slid with it).
const Line = tiwi(Row)`
  w-full
  h-5
  items-center
  justify-center
  gap-1.5
  text-white

  ${{
    ink: {
      dark: "text-[#1c1c1e]",
      black: "text-black",
      white: "text-white",
    },
  }}
`;

const MessageText = tiwi.text`
  text-xs
  font-medium
  text-white

  ${{
    ink: {
      dark: "text-[#1c1c1e]",
      black: "text-black",
      white: "text-white",
    },
  }}
`;

const Note = tiwi.text`
  text-sm
  text-white/70

  ${{
    ink: {
      dark: "text-[#1c1c1e]/80",
      black: "text-black",
      white: "text-white",
    },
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
  const { message, isCapsLock, note, whose, isNoteFading, isHidden, children } = props;

  const isDark = useInk("line")?.isDark;
  const said = (ink: "dark" | "black" | "white" | undefined) => (
    <Line role="none" $ink={ink}>
      {message && isCapsLock ? <Icon icon={arrowBigUpDash} size={14} stroke={2} /> : null}
      {!message && note ? <Note role="none" $ink={ink} $fades={isNoteFading}>{note}</Note> : <MessageText role="none" $ink={ink}>{message ?? ""}</MessageText>}
    </Line>
  );

  // The line has no test id, so that with another key it is another element, and what was in it is gone.
  return (
    <Layout role="none" testID="lock-secret" $hidden={isHidden}>
      <FieldRow role="none">{children}</FieldRow>
      <Message role="group" aria-label={message ?? note ?? ""} testID="lock-message">
        <Fragment key={whose}>
          <LockShade text="line" copy={message || note ? said(isDark ? "white" : "black") : null}>{said(isDark ? "dark" : undefined)}</LockShade>
        </Fragment>
      </Message>
    </Layout>
  );
};
