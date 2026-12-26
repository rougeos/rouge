// The title of a document, edited in place on its page (a note's; T791): one line of large
// semibold text with no box round it, over a DocumentText. It is the platform's text input
// underneath, so the caret, the selection, undo and spelling are a field's.
//
// It draws no focus ring: the caret shows the focus, as in a text view on macOS. Its side space is
// its own and is the text's too, so the two line up and the app puts them straight in the pane.
//
// A document of its own has a React `key` of its own: undo, a correction and an edit that arrives
// late then never reach another document.
import type { FC, Ref } from "react";
import type { Text } from "@rouge-kit/intl";
import type { HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { useDocumentType } from "./document-type.ts";

//
// Props.
//

export interface DocumentTitleProps {
  /** The title's accessible name. */
  readonly label: Text;
  readonly value: string;
  /** Shown while the title is empty. */
  readonly placeholder?: Text;
  /** What it does with misspelled words, as a text area's: nothing (`off`), mark them (`check`), or
   *  also correct a typing slip when the correction is near certain (`correct`, the default). */
  readonly spelling?: "off" | "check" | "correct";
  /** Takes the keyboard focus as it appears, only when nothing in the window has it (a window that
   *  opens). For a document the person just made, call `native.focus` with the `ref`. */
  readonly shouldAutoFocus?: boolean;
  readonly testID?: string;
  readonly ref?: Ref<HostNode>;
  readonly onChange?: (title: string) => void;
  /** Return in the title: a document moves the focus to its text. */
  readonly onSubmit?: (title: string) => void;
}

//
// Style.
//

const Title = tiwi.input`
  w-full
  min-w-0
  shrink-0
  px-6
  pt-5
  pb-1

  font-semibold
  text-primary-solid
  outline-none
  placeholder:text-placeholder
  selection:bg-selection
`;

//
// Component.
//

export const DocumentTitle: FC<DocumentTitleProps> = props => {
  const { label, value, placeholder, spelling = "correct", shouldAutoFocus, testID, ref, onChange, onSubmit } = props;
  const { title } = useDocumentType();

  return (
    <Title
      ref={ref}
      role="textbox"
      aria-label={label}
      value={value}
      placeholder={placeholder}
      spelling={spelling}
      autoFocus={shouldAutoFocus}
      testID={testID}
      style={{ size: title.size, lh: title.line }}
      onChangeText={onChange}
      onSubmit={onSubmit}
    />
  );
};
