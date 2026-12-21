// The app's window: a field that adds a note, the notes newest first, and Remove for the one
// selected. What it does with the database is its controller's (useNotes.ts); what is typed and
// selected, and every word, is here (kit/docs/app-structure.md; kit/docs/making-an-app.md, T244).
import { useState, type FC } from "react";
import { Button, Column, List, Row, TextInput, WindowFrame } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { strings } from "./strings.ts";
import { useNotes } from "./useNotes.ts";

//
// Props.
//

export interface TemplateProps {
  /** The window's id; its parts' ids are this with a suffix (`-field`, `-notes`). */
  readonly testID: string;
  /** The app's own window (main.tsx): the frame fills it, with the window's own controls.
   *  Without it, a drawn frame of `width` by `height`, as on the canvas. */
  readonly isAppWindow?: boolean;
  /** The drawn frame's width, in points. Default: 480. */
  readonly width?: number;
  /** The drawn frame's height, in points. Default: 560. */
  readonly height?: number;
}

//
// Style.
//

const Body = tiwi(Column)`
  flex-1
  gap-3
  p-4
`;

const AddRow = tiwi(Row)`
  items-center
  gap-2
`;

const FieldBox = tiwi.view`
  flex-1
`;

const Footer = tiwi(Row)`
  justify-end
`;

//
// Component.
//

export const Template: FC<TemplateProps> = props => {
  const { testID, isAppWindow, width = 480, height = 560 } = props;
  const { notes, add, remove } = useNotes();
  const [draft, setDraft] = useState("");
  const [selectedId, setSelectedId] = useState<string | undefined>(undefined);
  const canAdd = draft.trim() !== "";

  const addDraft = () => {
    if (!canAdd) {
      return;
    }
    add(draft.trim());
    setDraft("");
  };

  return (
    <WindowFrame title={strings.title} isAppWindow={isAppWindow} width={width} height={height} testID={testID}>
      <Body>
        <AddRow>
          <FieldBox>
            <TextInput label={strings.newNote} placeholder={strings.newNote} value={draft} testID={`${testID}-field`} onChange={setDraft} onSubmit={addDraft} />
          </FieldBox>
          <Button isDisabled={!canAdd} testID={`${testID}-add`} onPress={addDraft}>{strings.add}</Button>
        </AddRow>
        <List
          label={strings.notes}
          items={notes.map((note) => ({ id: String(note.id), title: note.title }))}
          selected={selectedId === undefined ? [] : [selectedId]}
          emptyText={strings.noNotes}
          className="flex-1"
          testID={`${testID}-notes`}
          onSelectionChange={(ids) => setSelectedId(ids[0])}
        />
        <Footer>
          <Button
            isDisabled={selectedId === undefined}
            testID={`${testID}-remove`}
            onPress={() => {
              if (selectedId !== undefined) {
                remove(Number(selectedId));
                setSelectedId(undefined);
              }
            }}
          >
            {strings.remove}
          </Button>
        </Footer>
      </Body>
    </WindowFrame>
  );
};
