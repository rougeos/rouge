// A system app's list of files with `<OpenWithFiles>`, as Files would use it, for open_with_files.py. A row
// is a case (OW_ROWS): Return on it, which is the window's as in Files, opens its file as a double click does, and asks where no app is used
// without asking; a row with `isAsked` asks at once, as an "Open With…" command. What came of it is said
// on the error stream.
import { useRef, useState, type FC } from "react";
import { openFile } from "@rouge-kit/apps";
import { List } from "@rouge-kit/components";
import { OpenWithFiles } from "@rouge-kit/open-with";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

interface Case {
  readonly id: string;
  readonly paths: readonly string[];
  readonly isAsked?: boolean;
}

const CASES: readonly Case[] = JSON.parse(process.env.OW_ROWS!);

//
// Style.
//

const Page = tiwi.view`
  w-full
  h-full
  bg-window-content
`;

//
// Component.
//

const Trial: FC = () => {
  const [selected, setSelected] = useState<readonly string[]>([CASES[0]!.id]);
  const [asked, setAsked] = useState<readonly string[]>();
  const asks = useRef(0);
  const say = (what: unknown) => console.error(`ow-said: ${JSON.stringify(what)}`);

  const ask = (paths: readonly string[]) => {
    asks.current += 1;
    setAsked(paths);
  };
  const open = async ([id]: readonly string[]) => {
    const { paths, isAsked } = CASES.find((row) => row.id === id)!;
    if (isAsked) {
      ask(paths);
      return;
    }
    const result = await openFile(paths[0]!);
    if (result.kind === "needsChoice") {
      ask(paths);
    } else {
      say({ kind: "opened", result: result.kind });
    }
  };

  return (
    <>
      <Page keys={["Enter"]} onKeyDown={(e) => e.key === "Enter" && void open(selected)}>
        <List label="Files" items={CASES.map((row) => ({ id: row.id, title: row.id }))} selected={selected} shouldAutoFocus testID="files" onSelectionChange={setSelected} onOpen={open} />
      </Page>
      {asked ? (
        <OpenWithFiles
          key={asks.current}
          paths={asked}
          onChosen={(appId) => say({ kind: "chosen", appId })}
          onDone={(outcome) => {
            say(outcome);
            setAsked(undefined);
          }}
        />
      ) : undefined}
    </>
  );
};

render(<Trial />);
