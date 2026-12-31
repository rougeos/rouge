// The editor of a document, written on its page (a note's; T791): one text field with no box round
// it, whose first line is the title, over text with lists. It takes the height its column has left
// and scrolls inside, its bar at the pane's edge. A press anywhere under a short text is a press in
// it. It is the platform's text input underneath, so the caret, the selection, undo and spelling are
// a field's; a TextArea is the control, for a few lines in a form.
//
// Lists start as they are typed, at a line's start: `- ` or `* ` a bullet, `1. ` or `1) ` a number,
// `[] ` a task, whose box a press turns. A numbered list starts at the number typed, up to 999, and
// keeps it when its first item goes; two that meet are one, which goes on from the upper. One undo
// gives the typed characters back, and they stay text. Return goes on with the list, and in an empty
// item leaves it; Tab and Shift+Tab nest. A toolbar's button for tasks has the field do it,
// `native.edit(editor, "taskList")`, which gives it the focus back: the person types the task next.
//
// Elsewhere Tab types a tab, as in every document. Control-Tab goes on to the next control, which a
// screen reader says after the document's name.
//
// Its value is one string, which an app keeps as it is: the title, then the lines, a list's with
// their marks (`- `, `1. `, `- [ ] `, `- [x] `; two spaces a level), and a backslash before a line
// that only looks like an item. It is this editor's to read and write. It looks like Markdown and is
// not: an app gives it to no Markdown reader, and puts no Markdown in it. For a list of documents or
// a search, `readDocument(value)` gives the title and the lines without their marks. A title and a
// text from elsewhere become a value with `plainDocument({ title, text })`.
//
// It draws no focus ring: the caret shows the focus, as in a text view on macOS. Its space at the
// sides is its own, so the app puts it straight in the pane, in a column.
//
// A document of its own has a React `key` of its own: undo, a correction and an edit that arrives
// late then never reach another document.
//
// Where the person left it: `onPlaceChange` tells the caret or selection and what is at the top, plain
// data for the app to keep by the document, and `place` gives it back as the document opens, in its
// first frame. It is told half a second after the last move, every five seconds while they go on, and
// at once as the editor goes (another document, the window taken down) and as the app's process ends
// (`onClosing`). A place from before the text changed goes to the nearest one there is. It is read
// when the editor is built, so a later one moves nothing, and a selection the app sets wins.
import { useLayoutEffect, useRef, useState, type FC, type Ref } from "react";
import { t, type Text } from "@rouge-kit/intl";
import { onClosing, type HostNode, type TextSelection, type TextTop } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Column } from "./column.tsx";

//
// Types.
//

/** Where a person was in a document: plain data, to keep as it is (it goes into JSON whole). */
export interface DocumentPlace {
  /** The caret, or the selection: offsets into the value. */
  readonly selection: TextSelection;
  /** What was at the top; absent where it was not scrolled. */
  readonly top?: TextTop;
}

//
// Constants.
//

/** How long after the last move a place is told, and at the latest while the moves go on. */
const QUIET = 500;
const AT_LATEST = 5000;

/** A document opens at its start: a field's caret is at the end of its text otherwise, and the first
 *  focus would scroll a long one to its end. */
const START = { start: 0, end: 0 } as const;

//
// Props.
//

export interface DocumentEditorProps {
  /** The document's accessible name. */
  readonly label: Text;
  readonly value: string;
  /** Shown where the title goes while the document is empty. */
  readonly placeholder?: Text;
  /** What it does with misspelled words, as a text area's: nothing (`off`, for text that is not
   *  prose), mark them (`check`), or also correct a typing slip when the correction is near certain
   *  (`correct`, the default). */
  readonly spelling?: "off" | "check" | "correct";
  /** Takes the keyboard focus as it appears, only when nothing in the window has it (a window that
   *  opens). For a document the person just made, call `native.focus` with the `ref`. */
  readonly shouldAutoFocus?: boolean;
  /** When its text fits, a drag still stretches the document and springs it back
   *  (`bounce-always-y` on its field). Off by default: a text with nothing to scroll does not
   *  move. */
  readonly shouldBounce?: boolean;
  /** Where the document opens: what `onPlaceChange` last told for it. Read once, as the editor is
   *  built. Without one it opens at its start. */
  readonly place?: DocumentPlace;
  readonly testID?: string;
  readonly ref?: Ref<HostNode>;
  readonly onChange?: (value: string) => void;
  /** The person's place in the document moved. Give the editor a `key` for each document, so that
   *  a place is never told for another. */
  readonly onPlaceChange?: (place: DocumentPlace) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  flex-1
  min-h-0
`;

// As tall as the layout whatever its text: a shorter text's field fills it, a longer one scrolls.
const Page = tiwi.input`
  w-full
  min-w-0
  min-h-full
  max-h-full
  px-6
  pt-5
  pb-6

  text-sm
  text-primary-solid
  outline-none
  placeholder:text-secondary
  selection:bg-selection

  ${{
    bounce: "bounce-always-y",
  }}
`;

//
// Component.
//

export const DocumentEditor: FC<DocumentEditorProps> = props => {
  const { label, value, placeholder, spelling = "correct", shouldAutoFocus, shouldBounce = false, place, testID, ref, onChange, onPlaceChange } = props;
  const [opening] = useState(place);
  const isKept = place !== undefined || onPlaceChange !== undefined;
  const tellRef = useRef(onPlaceChange);
  // What is to be told: the latest place, when it is due, and the timer for it.
  const moved = useRef<{ place: DocumentPlace; due?: number; timer?: ReturnType<typeof setTimeout> }>({ place: opening ?? { selection: START } });

  const tell = () => {
    const now = moved.current;
    clearTimeout(now.timer);
    if (now.due !== undefined) {
      now.due = undefined;
      tellRef.current?.(now.place);
    }
  };
  const tellNowRef = useRef(tell);

  const move = (to: DocumentPlace) => {
    const now = moved.current;
    now.place = to;
    now.due ??= Date.now() + AT_LATEST;
    clearTimeout(now.timer);
    now.timer = setTimeout(tell, Math.max(0, Math.min(QUIET, now.due - Date.now())));
  };

  useLayoutEffect(() => {
    tellRef.current = onPlaceChange;
  });
  useLayoutEffect(() => {
    const flush = () => tellNowRef.current();
    const stop = onClosing(flush);
    return () => {
      stop();
      flush();
    };
  }, []);

  return (
    <Layout role="none">
      <Page
        ref={ref}
        $bounce={shouldBounce}
        multiline
        document
        insertsTab
        role="textbox"
        aria-label={label}
        aria-description={t`Press Control-Tab to leave the text.`}
        value={value}
        placeholder={placeholder}
        spelling={spelling}
        initialSelection={opening?.selection ?? START}
        // An app that keeps places has each document at its own: without one, at its start.
        initialScroll={opening?.top ? { line: opening.top } : isKept ? "start" : undefined}
        onSelectionChange={onPlaceChange && (selection => move({ ...moved.current.place, selection }))}
        onTextTopChange={onPlaceChange && (top => move({ selection: moved.current.place.selection, top }))}
        autoFocus={shouldAutoFocus}
        testID={testID}
        onChangeText={onChange}
      />
    </Layout>
  );
};
