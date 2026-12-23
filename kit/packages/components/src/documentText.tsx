// The text of a document, written on its page (a note's; T791): plain text with no box round it,
// which takes the height its column has left and scrolls inside, its bar at the pane's edge. A
// press anywhere under a short text is a press in it. It is the platform's text input underneath,
// so the caret, the selection, undo and spelling are a field's; a TextArea is the control, for a
// few lines in a form.
//
// Tab types a tab, as in every document. Control-Tab goes on to the next control and Shift-Tab back
// to the title. On macOS Control-Tab does not reach the text: Escape, then Tab, leaves it there. A
// screen reader says the way out after the text's name.
//
// It draws no focus ring: the caret shows the focus, as in a text view on macOS. Its side space is
// its own and is DocumentTitle's too, so the app puts it straight in the pane, in a column.
//
// A document of its own has a React `key` of its own: undo, a correction and an edit that arrives
// late then never reach another document.
import type { FC, Ref } from "react";
import { currentPlatform } from "@rouge-kit/commands";
import { t, type Text } from "@rouge-kit/intl";
import type { HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column.tsx";
import { useDocumentType } from "./document-type.ts";

//
// Constants.
//

/** A document opens at its start: a field's caret is at the end of its text otherwise, and the first
 *  focus (Return in the title, Tab) would scroll a long one to its end. */
const START = { start: 0, end: 0 } as const;

//
// Props.
//

export interface DocumentTextProps {
  /** The text's accessible name. */
  readonly label: Text;
  readonly value: string;
  /** Shown while the text is empty. */
  readonly placeholder?: Text;
  /** What it does with misspelled words, as a text area's: nothing (`off`, for text that is not
   *  prose), mark them (`check`), or also correct a typing slip when the correction is near certain
   *  (`correct`, the default). */
  readonly spelling?: "off" | "check" | "correct";
  /** Takes the keyboard focus as it appears, only when nothing in the window has it (a window that
   *  opens). To move the focus here later, call `native.focus` with the `ref`. */
  readonly shouldAutoFocus?: boolean;
  readonly testID?: string;
  readonly ref?: Ref<HostNode>;
  readonly onChange?: (text: string) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  flex-1
  min-h-0
`;

// As tall as the layout whatever its text: a shorter text's field fills it, a longer one scrolls.
const Body = tiwi.input`
  w-full
  min-w-0
  min-h-full
  max-h-full
  px-6
  pt-1
  pb-6

  text-primary-solid
  outline-none
  placeholder:text-placeholder
  selection:bg-selection
`;

//
// Component.
//

export const DocumentText: FC<DocumentTextProps> = props => {
  const { label, value, placeholder, spelling = "correct", shouldAutoFocus, testID, ref, onChange } = props;
  const { text } = useDocumentType();
  const wayOut = currentPlatform() === "mac" ? t`Press Escape, then Tab, to leave the text.` : t`Press Control-Tab to leave the text.`;

  return (
    <Layout role="none">
      <Body
        ref={ref}
        multiline
        insertsTab
        role="textbox"
        aria-label={label}
        aria-description={wayOut}
        value={value}
        placeholder={placeholder}
        spelling={spelling}
        initialSelection={START}
        autoFocus={shouldAutoFocus}
        testID={testID}
        style={{ size: text.size, lh: text.line }}
        onChangeText={onChange}
      />
    </Layout>
  );
};
