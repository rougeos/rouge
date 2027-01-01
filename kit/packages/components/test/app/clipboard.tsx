// Files and text through the clipboard (test/clipboard.py, T3076). Keys, with Control: G copies the files of
// CLIP_FILES (a JSON list), T copies a text, R reads the clipboard, L reads it after an await, U asks the
// backend itself to read it six seconds later, B counts. A button and an item of the menu bar read it too, and the
// app asks the backend once by itself as it starts. What came of each, and what useClipboard says, is in
// the readouts.
import { useEffect, useState, type FC } from "react";
import {
  command, CommandWindow, defineShortcuts, item, STANDARD_COMMANDS, STANDARD_SHORTCUTS, useCommandHandler,
  useCommandRegistry, type MenuBarMenu,
} from "@rouge-kit/commands";
import { addKeyListener, native, render, request, useClipboard } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Button, Column, CommandMenuBar } from "../../src/index.ts";

//
// Constants.
//

const ReadCommand = command("clip.read", { title: "Read" });
const KEYMAP = defineShortcuts([...STANDARD_COMMANDS, ReadCommand], { ...STANDARD_SHORTCUTS, "clip.read": "none" });
const MENUS: readonly MenuBarMenu[] = [{ title: "Clip", items: [item(ReadCommand)] }];
const FILES: readonly string[] = JSON.parse(process.env.CLIP_FILES ?? "[]");
/** More than this of a text is said by its length. */
const SHOWN = 200;
const LATE_MS = 6000;

//
// Props.
//

interface OutProps {
  readonly id: string;
  readonly value: string;
}

interface HandlerProps {
  readonly onRun: () => void;
}

//
// Style.
//

const Page = tiwi(Column)`
  w-full
  h-full
  gap-2
  pt-10
  px-4
  bg-surface-1
`;

const Readout = tiwi.text`
  text-xs
`;

//
// Component.
//

const Out: FC<OutProps> = props => {
  const { id, value } = props;
  return <Readout testID={`out-${id}`} role="status" aria-label={`out-${id}=${value}`}>{`${id}=${value}`}</Readout>;
};

const ReadHandler: FC<HandlerProps> = props => {
  const { onRun } = props;
  useCommandHandler(ReadCommand, onRun);
  return undefined;
};

/** `asked`: whether the backend took a read that no press asks for. */
function askUnasked(): string {
  try {
    request({ op: "readClipboard", req: 1_000_000 });
    return "taken";
  } catch (e) {
    return `error: ${(e as Error).message}`;
  }
}

const Content: FC = () => {
  const registry = useCommandRegistry(KEYMAP, MENUS);
  const { hasFiles, hasText } = useClipboard();
  const [read, setRead] = useState("none");
  const [reads, setReads] = useState(0);
  const [copy, setCopy] = useState("none");
  const [start, setStart] = useState("none");
  const [late, setLate] = useState("none");
  const [beats, setBeats] = useState(0);

  const answered = (said: string) => {
    setRead(said);
    setReads(n => n + 1);
  };

  const readNow = () => {
    void native.readClipboard().then(
      ({ files, text }) => answered(JSON.stringify({ files: files.length > 20 ? files.length : files, text: (text?.length ?? 0) > SHOWN ? text!.length : (text ?? null) })),
      (e: Error) => answered(`error: ${e.message}`),
    );
  };

  useEffect(() => {
    const timer = setTimeout(() => setStart(askUnasked()), 2000);
    return () => clearTimeout(timer);
  }, []);

  useEffect(
    () =>
      addKeyListener(e => {
        if (!e.cmd || e.repeat) {
          return false;
        }
        switch (e.key) {
          case "g":
            void native.copy({ files: FILES }).then(() => setCopy("files"), (error: Error) => setCopy(`error: ${error.message}`));
            return true;
          case "t":
            void native.copy("words").then(isTaken => setCopy(isTaken ? "text" : "refused"));
            return true;
          case "r":
            readNow();
            return true;
          case "l":
            void new Promise(done => setTimeout(done, 10))
              .then(() => native.readClipboard())
              .then(() => setLate("taken"), (error: Error) => setLate(`error: ${error.message}`));
            return true;
          case "b":
            setBeats(n => n + 1);
            return true;
          case "u":
            setTimeout(() => setLate(askUnasked()), LATE_MS);
            return true;
          default:
            return false;
        }
      }),
    [],
  );

  return (
    <CommandWindow registry={registry}>
      <ReadHandler onRun={readNow} />
      <Page>
        <CommandMenuBar registry={registry} testID="bar" title={menu => <Button>{menu.title}</Button>} />
        <Button testID="read" onPress={readNow}>Read</Button>
        <Out id="kinds" value={`${hasFiles ? "files" : ""},${hasText ? "text" : ""}`} />
        <Out id="read" value={read} />
        <Out id="reads" value={String(reads)} />
        <Out id="copy" value={copy} />
        <Out id="start" value={start} />
        <Out id="late" value={late} />
        <Out id="beats" value={String(beats)} />
      </Page>
    </CommandWindow>
  );
};

render(<Content />);
