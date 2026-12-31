// The dialogs that a file app shows for other apps (test/window_parent.py, T1070), written as an app writes
// them: for each request an ordinary `<Window>` of its own size, given what the request says of the
// window that asked. Not a `<Dialog>`, whose content is a question's: this one is as wide as a file window.
//
// The focus starts in the list. Space shows the file in Quick Look over the dialog; Escape dismisses
// that first, and only the next one cancels, as the Cancel button hears it.
//
// The files are drawn here and are not on the disk, so Open answers as Cancel does. Folders are read from the
// disk: Open gives what the person chose to `turn.pinChoice`, and answers with that. With none selected it is the
// folder that is shown.
//
// Where the request has `access`, the person chooses between saving and reading only (T1718). How that looks in
// Files is the design round's (T659): this is one plain way.
import { useEffect, useState, useSyncExternalStore, type FC } from "react";
import { open as openFile, readdir } from "node:fs/promises";
import { serveFileRequests, type FileAccess, type FileAnswer, type FileRequest, type OpenRequest, type PickedItem, type PinResult, type RequestTurn } from "@rouge-kit/apps";
import { CloseQuickLook, CommandWindow, defineShortcuts, NextPage, PreviousPage, ShowQuickLook, STANDARD_SHORTCUTS, useCommandHandler, useCommandRegistry } from "@rouge-kit/commands";
import { Button, Checkbox, Column, List, QuickLook, Row, Toolbar, ToolbarTitle, WindowContent, WindowFrame, type QuickLookItem } from "@rouge-kit/components";
import { identifyEntries, type Identity } from "@rouge-kit/fs";
import { decodedImage, render, Window, type WindowSize } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

interface Asked {
  readonly request: FileRequest;
  readonly turn: RequestTurn;
  readonly answer: (answer: FileAnswer) => void;
}

/** The folder that is shown, and the folders in it. */
interface Listing {
  readonly identity: Identity;
  readonly folders: readonly (PickedItem & { readonly name: string })[];
}

//
// Constants.
//

const REFUSALS = {
  changed: "This folder has changed. Choose it again.",
  folderUnavailable: "This folder is not there any more.",
  nameRefused: "This disk does not take such a name.",
  noAnswer: "The disk does not answer. Try again.",
  noRoom: "There is not enough room on the disk to save over this file.",
  roomUnknown: "The disk does not say whether it has room to save over this file.",
  notAllowed: "Apps can’t be given this folder. Choose one inside it.",
  notReadable: "You can’t read this. Choose something else.",
} satisfies Record<Exclude<PinResult["kind"], "pinned" | "superseded">, string>;

const SIZE: WindowSize = { width: 860, height: 560 };
const KEYMAP = defineShortcuts([ShowQuickLook, CloseQuickLook, PreviousPage, NextPage], {
  "file.quickLook": STANDARD_SHORTCUTS["file.quickLook"],
  "file.closeQuickLook": STANDARD_SHORTCUTS["file.closeQuickLook"],
  "go.previousPage": STANDARD_SHORTCUTS["go.previousPage"],
  "go.nextPage": STANDARD_SHORTCUTS["go.nextPage"],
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

async function listFolders(path: string): Promise<Listing> {
  const folder = await openFile(path);
  try {
    const names = (await readdir(path, { withFileTypes: true })).filter(entry => entry.isDirectory()).map(({ name }) => name).sort();
    const { directory, entries } = await identifyEntries(folder.fd, names);
    return { identity: directory, folders: names.map((name, i) => ({ name, identity: entries[i]! })) };
  } finally {
    await folder.close();
  }
}

serveFileRequests({
  serves: ["openFiles", "openFolders", "access"],
  choose: (request, turn) => new Promise(resolve => {
    const asked: Asked = {
      request,
      turn,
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

interface AccessChoiceProps {
  readonly access: FileAccess | undefined;
  readonly onChange: (access: FileAccess) => void;
}

interface ChooserProps {
  readonly begins: FileAccess | undefined;
  readonly onCancel: () => void;
  readonly onOpen: () => void;
}

interface FolderChooserProps {
  readonly request: OpenRequest;
  readonly turn: RequestTurn;
  readonly onAnswer: (answer: FileAnswer) => void;
}

interface FileDialogProps {
  readonly asked: Asked;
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
  items-center
  gap-2
  p-3
`;

const Beside = tiwi(Column)`
  flex-1
  min-w-0
`;

const Refusal = tiwi.text`
  text-xs
  text-secondary
  px-3
  pt-3
`;

const Page = tiwi(Column)`
  w-full
  h-full
`;

//
// Component.
//

/** Nothing where the request has no choice. */
const AccessChoice: FC<AccessChoiceProps> = props => {
  const { access, onChange } = props;

  return (
    <Beside>
      {access !== undefined ? (
        <Checkbox isChecked={access === "read"} testID="fd-read" onChange={isRead => onChange(isRead ? "read" : "save")}>Read only</Checkbox>
      ) : undefined}
    </Beside>
  );
};

const Chooser: FC<ChooserProps> = props => {
  const { begins, onCancel, onOpen } = props;
  const [access, setAccess] = useState(begins);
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
        <AccessChoice access={access} onChange={setAccess} />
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

const FolderChooser: FC<FolderChooserProps> = props => {
  const { request, turn, onAnswer } = props;
  const [access, setAccess] = useState(request.access);
  const [listing, setListing] = useState<Listing | undefined>(undefined);
  const [selected, setSelected] = useState<string | undefined>(undefined);
  const [refusal, setRefusal] = useState<string | undefined>(undefined);
  // This example begins at the root where the app names no folder, or one whose name is no text.
  const path = typeof request.folder === "string" ? request.folder : "/";
  useEffect(() => {
    listFolders(path).then(setListing, () => setRefusal(REFUSALS.folderUnavailable));
  }, [path]);

  const select = (ids: readonly string[]) => {
    setSelected(ids[0]);
    // It was about the one before.
    setRefusal(undefined);
  };
  const choose = async () => {
    if (!listing) return;
    const item = listing.folders.find(({ name }) => name === selected) ?? { name: "", identity: listing.identity };
    const result = await turn.pinChoice({ folder: path, folderIdentity: listing.identity, items: [item] });
    if (result.kind === "pinned") {
      onAnswer({ kind: "chosen", choice: result.choice, filter: undefined, access });
    } else if (result.kind !== "superseded") {
      setRefusal(REFUSALS[result.kind]);
    }
  };

  return (
    <Page>
      <Files>
        <List
          label="Folders"
          items={(listing?.folders ?? []).map(({ name }) => ({ id: name, title: name }))}
          selected={selected === undefined ? [] : [selected]}
          shouldAutoFocus
          testID="fd-folders"
          onSelectionChange={select}
        />
      </Files>
      {refusal !== undefined ? <Refusal testID="fd-refusal">{refusal}</Refusal> : undefined}
      <Actions>
        <AccessChoice access={access} onChange={setAccess} />
        <Button isCancel testID="fd-cancel" onPress={() => onAnswer({ kind: "canceled" })}>Cancel</Button>
        <Button isDefault testID="fd-open" onPress={() => void choose()}>Open</Button>
      </Actions>
    </Page>
  );
};

const FileDialog: FC<FileDialogProps> = props => {
  const { asked } = props;
  const { request, turn, answer } = asked;
  const registry = useCommandRegistry(KEYMAP);
  const cancel = () => answer({ kind: "canceled" });
  const title = request.title ?? "Open";

  return (
    <Window id={`dialog:${request.id}`} title={title} parent={request.parent} isModal={request.isModal} initialSize={SIZE} onClose={cancel}>
      <CommandWindow registry={registry}>
        <WindowFrame isAppWindow layout="unified" title={title} toolbar={<Toolbar><ToolbarTitle title={title} /></Toolbar>}>
          <WindowContent isAlone>
            {request.kind === "open" && request.picks === "folders" ? (
              <FolderChooser request={request} turn={turn} onAnswer={answer} />
            ) : (
              <Chooser begins={request.kind === "open" ? request.access : undefined} onCancel={cancel} onOpen={cancel} />
            )}
          </WindowContent>
        </WindowFrame>
      </CommandWindow>
    </Window>
  );
};

const App: FC = () => {
  const all = useSyncExternalStore(onChange, () => open.all);

  return all.map(asked => <FileDialog key={asked.request.id} asked={asked} />);
};

render(<App />);
