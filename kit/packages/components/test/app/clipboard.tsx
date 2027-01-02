// Files and text through the clipboard (test/clipboard.py, T3076). Keys, with Control: G copies the files of
// CLIP_FILES (a JSON list), T copies a text, R reads the clipboard, L reads it after an await, U asks the
// backend itself to read it six seconds later, B counts, M and N copy what a caller may not. A button and an item of the menu bar read it too, and the
// app asks the backend once by itself as it starts. What came of each, and what useClipboard says, is in
// the readouts.
//
// With CLIP_TWO=1 it has two windows that show the same, `b` opened over `a` and larger: J copies a text and
// closes `b` at once, K reads and closes `b` at once, O opens it again.
import { useEffect, useState, type FC } from "react";
import {
  command, CommandWindow, defineShortcuts, item, STANDARD_COMMANDS, STANDARD_SHORTCUTS, useCommandHandler,
  useCommandRegistry, type MenuBarMenu,
} from "@rouge-kit/commands";
import { addKeyListener, ClipboardError, native, render, request, useClipboard, Window } from "@rouge-kit/react";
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
const HAS_TWO = process.env.CLIP_TWO === "1";
const SMALL = { width: 300, height: 320 };
const LARGE = { width: 460, height: 420 };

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

/** What a rejection says to an app: its reason, or a message when it is not one of the clipboard's. */
const why = (e: Error) => `error: ${e instanceof ClipboardError ? e.reason : e.message}`;

/** `asked`: whether the backend took a read that no press asks for, sent to it directly. */
function askUnasked(): string {
  try {
    request({ op: "readClipboard", req: 1_000_000 });
    return "taken";
  } catch (e) {
    return why(e as Error);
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
  const [hasFirst, setHasFirst] = useState(true);
  const [hasSecond, setHasSecond] = useState(true);

  const answered = (said: string) => {
    setRead(said);
    setReads(n => n + 1);
  };

  const copyFiles = (files: readonly string[]) => {
    void native.copy({ files }).then(isTaken => setCopy(isTaken ? "files" : "refused"), (e: Error) => setCopy(why(e)));
  };

  const readNow = () => {
    void native.readClipboard().then(
      ({ files, text }) => answered(JSON.stringify({ files: files.length > 20 ? files.length : files, text: (text?.length ?? 0) > SHOWN ? text!.length : (text ?? null) })),
      (e: Error) => answered(why(e)),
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
            copyFiles(FILES);
            return true;
          case "m":
            // A mistake of the caller's: a path that is not a whole one, then no file at all.
            copyFiles(["relative"]);
            return true;
          case "n":
            copyFiles([]);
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
              .then(() => setLate("taken"), (error: Error) => setLate(why(error)));
            return true;
          case "b":
            setBeats(n => n + 1);
            return true;
          case "j":
            void native.copy("parting").then(isTaken => setCopy(isTaken ? "parting" : "refused"));
            setHasSecond(false);
            return true;
          case "k":
            readNow();
            setHasSecond(false);
            return true;
          case "o":
            setHasSecond(true);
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

  const readouts = (
    <>
      <Out id="kinds" value={`${hasFiles ? "files" : ""},${hasText ? "text" : ""}`} />
      <Out id="read" value={read} />
      <Out id="reads" value={String(reads)} />
      <Out id="copy" value={copy} />
      <Out id="start" value={start} />
      <Out id="late" value={late} />
      <Out id="beats" value={String(beats)} />
    </>
  );

  if (HAS_TWO) {
    return (
      <>
        {hasFirst && (
          <Window id="a" title="Clipboard a" size={SMALL} minSize={SMALL} onClose={() => setHasFirst(false)}>
            <Page>{readouts}</Page>
          </Window>
        )}
        {hasSecond && (
          <Window id="b" title="Clipboard b" size={LARGE} minSize={LARGE} onClose={() => setHasSecond(false)}>
            <Page>{readouts}</Page>
          </Window>
        )}
      </>
    );
  }

  return (
    <CommandWindow registry={registry}>
      <ReadHandler onRun={readNow} />
      <Page>
        <CommandMenuBar registry={registry} testID="bar" title={menu => <Button>{menu.title}</Button>} />
        <Button testID="read" onPress={readNow}>Read</Button>
        {readouts}
      </Page>
    </CommandWindow>
  );
};

render(<Content />);
