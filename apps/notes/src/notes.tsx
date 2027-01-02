import { useLayoutEffect, useMemo, useRef, useState, type FC } from "react";
import { CommandWindow, useCommandRegistry } from "@rouge-kit/commands";
import {
  Button, Column, DocumentEditor, Icon, List, readDocument, Row, WindowContent, WindowFrame,
} from "@rouge-kit/components";
import { circleAlert, notebookPen } from "@rouge-kit/icons";
import { searchKey, t, Tr, useLocale } from "@rouge-kit/intl";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { NOTES_KEYMAP, NOTES_MENUS } from "./commands.ts";
import { LOCAL_LIBRARY } from "./library.ts";
import { NotesToolbar } from "./notesToolbar.tsx";
import { EXCERPT_LENGTH, excerptOf, useNotes, type trackDrafts } from "./useNotes.ts";

//
// Props.
//

interface NotesProps {
  readonly isAppWindow?: boolean;
  readonly width?: number;
  readonly height?: number;
  readonly testID: string;
  readonly report?: ReturnType<typeof trackDrafts>;
}

//
// Style.
//

const Layout = tiwi(Row)`
  w-full
  h-full
  min-h-0
`;

const Library = tiwi(Column)`
  w-1/4
  min-w-[180px]
  max-w-[260px]
  shrink-0
  h-full
  min-h-0
`;

const Pane = tiwi(Column)`
  flex-1
  min-h-0
`;

const Empty = tiwi(Column)`
  flex-1
  items-center
  justify-center
  gap-3
  p-4
  text-warning
`;

const Heading = tiwi.text`
  text-xl
  font-semibold
  text-primary-solid
  text-center
  whitespace-normal
`;

const Hint = tiwi.text`
  text-sm
  text-secondary
  text-center
  whitespace-normal
`;

const Notice = tiwi(Row)`
  shrink-0
  me-2
  mb-2
  items-center
  gap-2
  p-2
  bg-notice-fill
  ring-[0.5px]
  ring-notice-line
  rounded-window-card
  corner-continuous
  text-warning

  ${{
    alone: "ms-2",
  }}
`;

const Warning = tiwi.text`
  flex-1
  text-sm
  text-primary-solid
  whitespace-normal
`;

//
// Component.
//

export const Notes: FC<NotesProps> = props => {
  const { isAppWindow, width = 860, height = 550, testID, report } = props;
  const registry = useCommandRegistry(NOTES_KEYMAP, isAppWindow ? NOTES_MENUS : undefined);
  const [isListHidden, setListHidden] = useState(false);
  const [search, setSearch] = useState("");
  const { language } = useLocale();
  const query = searchKey(search.trim());
  const { notes, note, place, failure, create, select, change, keepPlace, flush, retry } = useNotes(LOCAL_LIBRARY, !!query, report);
  const hasDraft = failure === "save" || failure === "conflict";
  const showsList = !isListHidden;
  // The open note's row follows the text as typed. Without a search it reads no
  // more of it than the other rows do, so that a key past the excerpt leaves
  // the list as it was.
  const openId = note?.noteId;
  const openText = note && (query ? note.document : excerptOf(note.document));
  const items = useMemo(() => notes.flatMap(row => {
    const isOpen = row.noteId === openId;
    let value = isOpen && openText !== undefined ? openText : row.document;
    if (!query) {
      // Don't show a fragment of a list marker from the next line.
      // SQLite's substr counts code points, including one past the excerpt.
      const first = value.indexOf("\n");
      const last = value.lastIndexOf("\n");
      if (last > first && Array.from(value.slice(first + 1)).length > EXCERPT_LENGTH) {
        value = value.slice(0, last);
      }
    }
    const { title, text } = readDocument(value);
    const preview = text.trim().replace(/\s+/g, " ");
    if (query && !searchKey(title).includes(query) && !searchKey(preview).includes(query)) {
      return [];
    }
    return [{
      id: row.noteId,
      title: title.trim() || t`Untitled`,
      subtitle: preview || t`No additional text`,
      isDisabled: hasDraft && !isOpen,
    }];
  }), [notes, openId, openText, query, hasDraft, language]);
  const selectRef = useRef(select);
  useLayoutEffect(() => {
    selectRef.current = select;
  });
  // The same element while the list shows the same, so that typing does not draw it again.
  const library = useMemo(() => (
    <Library role="none">
      <List
        label={t`Notes on this device`}
        items={items}
        selected={openId ? [openId] : []}
        reveal={openId}
        contentKey={query}
        look="accent"
        emptyText={query ? t`No matching notes` : t`No notes`}
        shouldBounce
        isInSidebar
        testID={`${testID}-list`}
        onSelectionChange={ids => {
          if (ids.length) {
            selectRef.current(ids[0]);
          }
        }}
      />
    </Library>
  ), [items, openId, query, testID, language]);
  const editor = useRef<HostNode>(null);
  // The app's window starts in the note it resumes, then in each new one.
  const [focusId, setFocusId] = useState(isAppWindow ? note?.noteId : undefined);

  // Selecting with arrows keeps focus in the list, so selection is not a reason to focus.
  useLayoutEffect(() => {
    if (focusId && editor.current) {
      native.focus(editor.current);
    }
  }, [focusId]);

  return (
    <CommandWindow registry={registry}>
      <WindowFrame
        title={t`Notes`}
        isAppWindow={isAppWindow}
        layout="unified"
        width={width}
        height={height}
        testID={testID}
        toolbar={
          <NotesToolbar
            count={notes.length}
            canCreate={!hasDraft}
            hasNote={!!note}
            showsList={showsList}
            search={{
              value: search,
              onChange: value => {
                flush();
                setSearch(value);
                setListHidden(false);
              },
            }}
            testID={`${testID}-toolbar`}
            onToggleList={() => setListHidden(hidden => !hidden)}
            onChecklist={() => {
              if (editor.current) native.edit(editor.current, "taskList");
            }}
            onCreate={() => {
              const id = create();
              if (id) {
                setSearch("");
                setFocusId(id);
              }
            }}
          />
        }
      >
        <Layout role="none">
          {showsList ? library : undefined}
          <Pane role="none">
            <WindowContent isAlone={!showsList} testID={`${testID}-content`}>
              <Pane key={note ? `${note.libraryId}:${note.noteId}` : "empty"} role="none">
                {note ? (
                  <DocumentEditor
                    label={t`Note`}
                    value={note.document}
                    placeholder={t`Title`}
                    shouldBounce
                    place={place}
                    testID={`${testID}-editor`}
                    ref={editor}
                    onChange={change}
                    onPlaceChange={keepPlace}
                  />
                ) : (
                  <Empty
                    role="status"
                    aria-label={notes.length ? t`Choose a note` : t`Write your first note`}
                    aria-description={t`Choose New Note to start writing.`}
                    testID={`${testID}-empty`}
                  >
                    <Icon icon={notebookPen} size={48} stroke={1} />
                    <Heading role="heading">
                      {notes.length ? <Tr>Choose a note</Tr> : <Tr>Write your first note</Tr>}
                    </Heading>
                    <Hint><Tr>Choose New Note to start writing.</Tr></Hint>
                  </Empty>
                )}
              </Pane>
            </WindowContent>
            {failure ? (
              <Notice role="status" $alone={!showsList} testID={`${testID}-notice`}>
                <Icon icon={circleAlert} size={18} />
                <Warning>
                  {failure === "save" ? <Tr>Couldn’t save. Keep Notes open.</Tr>
                    : failure === "conflict" ? <Tr>This note changed elsewhere.</Tr>
                    : failure === "create" ? <Tr>Couldn’t create a note. Try again.</Tr>
                    : <Tr>Couldn’t open that note. Try again.</Tr>}
                </Warning>
                {hasDraft ? (
                  <Button variant="primary" size="large" testID={`${testID}-retry`} onPress={retry}>
                    {failure === "conflict" ? t`Save a Copy` : t`Retry`}
                  </Button>
                ) : undefined}
              </Notice>
            ) : undefined}
          </Pane>
        </Layout>
      </WindowFrame>
    </CommandWindow>
  );
};
