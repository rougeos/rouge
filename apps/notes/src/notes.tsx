import { useLayoutEffect, useMemo, useRef, useState, type FC } from "react";
import { CommandWindow, useCommandRegistry } from "@rouge-kit/commands";
import {
  Button, Column, DocumentEditor, Icon, List, readDocument, Row, TextArea, TextInput, WindowContent, WindowFrame,
} from "@rouge-kit/components";
import { circleAlert, filePenLine, notebookPen } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { NOTES_KEYMAP } from "./commands.ts";
import { LOCAL_LIBRARY } from "./library.ts";
import { NotesToolbar } from "./notesToolbar.tsx";
import { useNotes } from "./useNotes.ts";

//
// Props.
//

interface NotesProps {
  readonly isAppWindow?: boolean;
  /** Only the canvas creates notes whose body is a complete DocumentEditor value. */
  readonly isDocumentPreview?: boolean;
  readonly width?: number;
  readonly height?: number;
  readonly testID: string;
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

const Page = tiwi(Pane)`
  ${{
    plain: `
      gap-3
      p-4
    `,
  }}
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
  const { isAppWindow, isDocumentPreview, width = 860, height = 550, testID } = props;
  const registry = useCommandRegistry(NOTES_KEYMAP);
  const usesDocuments = !!isDocumentPreview && !isAppWindow;
  const { notes, note, failure, create, select, changeTitle, changeBody, retry } = useNotes(LOCAL_LIBRARY, usesDocuments);
  const hasDraft = failure === "save" || failure === "conflict";
  const [isListHidden, setListHidden] = useState(false);
  const hasList = usesDocuments || notes.length > 0;
  const showsList = hasList && !isListHidden;
  const [search, setSearch] = useState("");
  const query = search.trim().toLocaleLowerCase();
  const items = useMemo(() => notes.flatMap(row => {
    const isOpen = row.noteId === note?.noteId;
    const { title, text } = usesDocuments
      ? readDocument(isOpen && note ? note.body : row.preview)
      : { title: row.title, text: row.preview };
    const preview = text.trim().replace(/\s+/g, " ");
    if (query && !title.toLocaleLowerCase().includes(query) && !preview.toLocaleLowerCase().includes(query)) {
      return [];
    }
    return [{
      id: row.noteId,
      title: title.trim() || t`Untitled`,
      subtitle: preview || t`No additional text`,
      isDisabled: hasDraft && !isOpen,
    }];
  }), [notes, note, usesDocuments, query, hasDraft]);
  const editor = useRef<HostNode>(null);
  const [createdId, setCreatedId] = useState<string>();

  // Selecting with arrows keeps focus in the list. Only a new note asks for it.
  useLayoutEffect(() => {
    if (createdId && editor.current) {
      native.focus(editor.current);
    }
  }, [createdId]);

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
            showsList={showsList}
            search={usesDocuments ? {
              value: search,
              onChange: value => {
                setSearch(value);
                setListHidden(false);
              },
            } : undefined}
            testID={`${testID}-toolbar`}
            onToggleList={hasList ? () => setListHidden(hidden => !hidden) : undefined}
            onCreate={() => {
              const id = create();
              if (id) {
                setSearch("");
                setCreatedId(id);
              }
            }}
          />
        }
      >
        <Layout role="none">
          {showsList ? (
            <Library role="none">
              <List
                label={t`Notes on this device`}
                items={items}
                selected={note ? [note.noteId] : []}
                reveal={note?.noteId}
                contentKey={query}
                look="accent"
                emptyText={query ? t`No matching notes` : t`No notes`}
                shouldBounce={usesDocuments}
                isInSidebar
                testID={`${testID}-list`}
                onSelectionChange={ids => {
                  if (ids.length) {
                    select(ids[0]);
                  }
                }}
              />
            </Library>
          ) : undefined}
          <Pane role="none">
            <WindowContent isAlone={!showsList} testID={`${testID}-content`}>
              <Page key={note ? `${note.libraryId}:${note.noteId}` : "empty"} role="none" $plain={!usesDocuments}>
                {note && usesDocuments ? (
                  <DocumentEditor
                    label={t`Note`}
                    value={note.body}
                    placeholder={t`Title`}
                    shouldBounce
                    testID={`${testID}-editor`}
                    ref={editor}
                    onChange={changeBody}
                  />
                ) : note ? (
                  <>
                    <TextInput
                      label={t`Note title`}
                      value={note.title}
                      placeholder={t`Title`}
                      size="large"
                      variant="light"
                      leading={filePenLine}
                      shouldAutoFocus
                      testID={`${testID}-title`}
                      onChange={changeTitle}
                    />
                    <TextArea
                      label={t`Note text`}
                      value={note.body}
                      placeholder={t`Start writing…`}
                      size="large"
                      minLines={failure ? 8 : 14}
                      maxLines={100}
                      testID={`${testID}-body`}
                      onChange={changeBody}
                    />
                  </>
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
              </Page>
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
