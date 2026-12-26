// The dialogs that a file app shows for other apps (test/window_parent.py, T1070), written as an app writes
// them: for each request an ordinary `<Window>` of its own size, given what the request says of the
// window that asked. Not a `<Dialog>`, whose content is a question's: this one is as wide as a file window.
//
// The focus starts in the list. Space shows the file in Quick Look over the dialog; Escape dismisses
// that first, and only the next one cancels, as the Cancel button hears it.
//
// The files are drawn here and are not on the disk, so Open answers as Cancel does. An app gives what
// the person chose to `turn.pinChoice`, and answers with that.
import { useState, useSyncExternalStore, type FC } from "react";
import { serveFileRequests, type FileAnswer, type FileRequest } from "@rouge-kit/apps";
import { CloseQuickLook, CommandWindow, defineShortcuts, ShowQuickLook, STANDARD_SHORTCUTS, useCommandHandler, useCommandRegistry } from "@rouge-kit/commands";
import { Button, Column, List, QuickLook, Row, Toolbar, ToolbarTitle, WindowContent, WindowFrame, type QuickLookItem } from "@rouge-kit/components";
import { decodedImage, render, Window, type WindowSize } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

interface Asked {
  readonly request: FileRequest;
  readonly answer: (answer: FileAnswer) => void;
}

//
// Constants.
//

const SIZE: WindowSize = { width: 860, height: 560 };
const KEYMAP = defineShortcuts([ShowQuickLook, CloseQuickLook], {
  "file.quickLook": STANDARD_SHORTCUTS["file.quickLook"],
  "file.closeQuickLook": STANDARD_SHORTCUTS["file.closeQuickLook"],
});

const drawn = (red: number) => {
  const side = 64;
  const made = decodedImage({ width: side, height: side, rgba: new Uint8Array(side * side * 4).map((_, i) => [red, 96, 176, 255][i % 4]!) });
  if (made.kind !== "decoded") throw new Error(`refused: ${made.kind}`);
  return made.image;
};
const FILES: readonly QuickLookItem[] = Array.from({ length: 12 }, (_, i) => ({
  id: `f${i}`,
  name: `Picture ${i + 1}.png`,
  kind: "image/png",
  thumbnail: drawn(40 + i * 16),
  open: () => new Promise<never>(() => {}),
}));
const ROWS = FILES.map(({ id, name }) => ({ id, title: name }));

/** The requests under way, each with its dialog. */
const open = { all: [] as readonly Asked[], listeners: new Set<() => void>() };
const change = (all: readonly Asked[]) => {
  open.all = all;
  open.listeners.forEach(listener => listener());
};
const onChange = (listener: () => void) => {
  open.listeners.add(listener);
  return () => void open.listeners.delete(listener);
};

serveFileRequests({
  serves: ["openFiles"],
  choose: (request, turn) => new Promise(resolve => {
    const asked: Asked = {
      request,
      answer: answer => {
        change(open.all.filter(other => other !== asked));
        resolve(answer);
      },
    };
    turn.signal.addEventListener("abort", () => asked.answer({ kind: "canceled" }));
    change([...open.all, asked]);
  }),
  active: () => open.all.map(({ request }) => ({ id: request.id, isWaitingForPerson: true })),
});

//
// Props.
//

interface ChooserProps {
  readonly onCancel: () => void;
  readonly onOpen: () => void;
}

interface FileDialogProps {
  readonly request: FileRequest;
  readonly onCancel: () => void;
  readonly onOpen: () => void;
}

//
// Style.
//

const Files = tiwi(Column)`
  flex-1
  min-h-0
`;

const Actions = tiwi(Row)`
  shrink-0
  justify-end
  gap-2
  p-3
`;

const Page = tiwi(Column)`
  w-full
  h-full
`;

//
// Component.
//

const Chooser: FC<ChooserProps> = props => {
  const { onCancel, onOpen } = props;
  const [selected, setSelected] = useState("f0");
  const [isLooking, setIsLooking] = useState(false);
  useCommandHandler(ShowQuickLook, () => setIsLooking(!isLooking));
  const at = FILES.findIndex(({ id }) => id === selected);

  return (
    <Page>
      <Files>
        <List label="Files" items={ROWS} selected={[selected]} shouldAutoFocus testID="fd-files" onSelectionChange={ids => setSelected(ids[0] ?? selected)} />
      </Files>
      <Actions>
        <Button isCancel testID="fd-cancel" onPress={onCancel}>Cancel</Button>
        <Button isDefault testID="fd-open" onPress={onOpen}>Open</Button>
      </Actions>
      {isLooking ? (
        <QuickLook
          item={FILES[at]!}
          testID="fd-look"
          onStep={by => setSelected(FILES[at + by]?.id ?? selected)}
          onOpen={onOpen}
          onClose={() => setIsLooking(false)}
        />
      ) : undefined}
    </Page>
  );
};

const FileDialog: FC<FileDialogProps> = props => {
  const { request, onCancel, onOpen } = props;
  const registry = useCommandRegistry(KEYMAP);
  const title = request.title ?? "Open";

  return (
    <Window id={`dialog:${request.id}`} title={title} parent={request.parent} isModal={request.isModal} initialSize={SIZE} onClose={onCancel}>
      <CommandWindow registry={registry}>
        <WindowFrame isAppWindow layout="unified" title={title} toolbar={<Toolbar><ToolbarTitle title={title} /></Toolbar>}>
          <WindowContent isAlone>
            <Chooser onCancel={onCancel} onOpen={onOpen} />
          </WindowContent>
        </WindowFrame>
      </CommandWindow>
    </Window>
  );
};

const App: FC = () => {
  const all = useSyncExternalStore(onChange, () => open.all);

  return all.map(({ request, answer }) => (
    <FileDialog key={request.id} request={request} onCancel={() => answer({ kind: "canceled" })} onOpen={() => answer({ kind: "canceled" })} />
  ));
};

render(<App />);
