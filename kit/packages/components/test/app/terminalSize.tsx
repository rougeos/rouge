// A window that attaches to a shell-like stand-in with the size of its view (test/terminal_size.py,
// T2918). `TS_MODE=guessed` attaches with 24 rows and 80 columns instead, as an app did before.
// Says "ts-attached: {columns, rows, ms}" when the prompt is written, and "ts-resized: {columns,
// rows}" for every size that the shell is told after that. "Larger" changes the text's size.
import { useEffect, useState, type FC } from "react";
import { Button, TerminalView, useTerminal, type TerminalSize } from "@rouge-kit/components";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Style.
//

const Page = tiwi.view`
  w-full
  h-full
  flex-col
  bg-surface-1
`;

const Body = tiwi.view`
  flex-1
`;

//
// Component.
//

const GUESS = { columns: 80, rows: 24 };
const taken = async () => "written" as const;
const nothing = () => {};
const refused = async () => false;
const resized = async (size: TerminalSize) => {
  console.error(`ts-resized: ${JSON.stringify(size)}`);
  return "written" as const;
};

const App: FC = () => {
  const [textSize, setTextSize] = useState(13);
  const terminal = useTerminal({ onInput: taken, onBell: nothing, onTitleChange: nothing });

  useEffect(() => {
    const closed = new AbortController();
    const began = performance.now();
    void (async () => {
      const size = process.env.TS_MODE === "guessed" ? GUESS : await terminal.measured(closed.signal);
      if (!size || closed.signal.aborted) {
        return;
      }
      // The session: it has the size it was attached with, says it and then the prompt.
      terminal.reset();
      terminal.setSize(size);
      const written = terminal.write(new TextEncoder().encode("p $ \nn\n"));
      terminal.goLive();
      await written;
      console.error(`ts-attached: ${JSON.stringify({ ...size, ms: Math.round(performance.now() - began) })}`);
    })();
    return () => closed.abort();
  }, [terminal]);

  return (
    <Page>
      <Button testID="larger" onPress={() => setTextSize(20)}>Larger</Button>
      <Body>
        <TerminalView terminal={terminal} label="Terminal" textSize={textSize} onResize={resized} onInputRefused={nothing} onOpenLink={nothing} onConfirmPaste={refused} />
      </Body>
    </Page>
  );
};

render(<App />);
