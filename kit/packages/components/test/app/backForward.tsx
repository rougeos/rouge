// The mouse's back and forward buttons (test/back_forward.py, T548): a window with six places,
// starting at the third, whose Back and Forward are the standard commands; a pad that is dragged,
// a field, a popover, and a dialog with pages and a Back of its own. Its state goes to its log at
// each change: the inspect tree leaves out what is under an open popover or dialog.
import { useEffect, useState, type FC } from "react";
import { Back, CommandScope, CommandWindow, defineShortcuts, Forward, STANDARD_ALTERNATES, STANDARD_SHORTCUTS, useCommandHandler, useCommandRegistry } from "@rouge-kit/commands";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, Dialog, Popover, Row } from "../../src/index.ts";

//
// Constants.
//

const LAST = 5;
const KEYMAP = defineShortcuts([Back, Forward], {
  "go.back": STANDARD_SHORTCUTS["go.back"],
  "go.forward": STANDARD_SHORTCUTS["go.forward"],
}, {
  "go.back": STANDARD_ALTERNATES["go.back"],
  "go.forward": STANDARD_ALTERNATES["go.forward"],
});

//
// Props.
//

interface PlacesProps {
  readonly place: number;
  readonly onGo: (place: number) => void;
}

//
// Style.
//

const Page = tiwi(Column)`
  w-full
  h-full
  gap-3
  p-4
  bg-surface-1
`;

const Pad = tiwi.view`
  w-32
  h-20
  bg-fill-2
`;

const Field = tiwi.input`
  w-40
  h-8
  bg-fill-2
`;

const Details = tiwi.text`
  text-xs
`;

//
// Component.
//

const Places: FC<PlacesProps> = props => {
  const { place, onGo } = props;
  useCommandHandler(Back, () => onGo(place - 1), { isEnabled: place > 0 });
  useCommandHandler(Forward, () => onGo(place + 1), { isEnabled: place < LAST });
  return undefined;
};

const App: FC = () => {
  const registry = useCommandRegistry(KEYMAP);
  const [place, setPlace] = useState(2);
  const [page, setPage] = useState(2);
  const [drags, setDrags] = useState(0);
  const [isPopoverOpen, setIsPopoverOpen] = useState(false);
  const [isDialogOpen, setIsDialogOpen] = useState(false);
  useEffect(() => {
    console.error(JSON.stringify({ event: "state", place, page, drags, popover: isPopoverOpen, dialog: isDialogOpen }));
  }, [place, page, drags, isPopoverOpen, isDialogOpen]);
  return (
    <CommandWindow registry={registry}>
      <Places place={place} onGo={setPlace} />
      <Page testID="page">
        <Row className="gap-3">
          <Pad testID="pad" onTrack={e => { if (e.phase === "move") setDrags(n => n + 1); }} />
          <Field testID="field" aria-label="Name" />
          <Button testID="pop-open" onPress={() => setIsPopoverOpen(true)}>Details</Button>
          <Button testID="dialog-open" onPress={() => setIsDialogOpen(true)}>Dialog</Button>
        </Row>
      </Page>
      {isPopoverOpen ? (
        <Popover anchor="pop-open" label="Details" onClose={() => setIsPopoverOpen(false)} testID="pop">
          <Details>Details</Details>
        </Popover>
      ) : undefined}
      {isDialogOpen ? (
        <CommandScope name="dialog" isModal>
          <Places place={page} onGo={setPage} />
          <Dialog title="Pages" onConfirm={() => setIsDialogOpen(false)} onCancel={() => setIsDialogOpen(false)} testID="dlg" />
        </CommandScope>
      ) : undefined}
    </CommandWindow>
  );
};

render(<App />);
