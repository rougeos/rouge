// Two terminals as two tabs, each `useTerminal` held above its view (test/terminal_tabs.py, T2819):
// only the chosen tab has a TerminalView. "Print" writes a line into the first tab, and a title,
// while the other is shown. Says "tt-engine: ENGINE" once: the built engine reads escape codes, the
// stand-in of a module without it reads a script (docs/terminal.md).
import { useEffect, useRef, useState, type FC } from "react";
import { Button, TerminalView, useTerminal, type TerminalHandle } from "@rouge-kit/components";
import { render } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Constants.
//

const LINES = 100;
/** Each engine reads its own half and leaves the other: the title says which it was. */
const ASKING = "t stand-in\n\u001b]0;real\u0007\n";
const HISTORY = {
  real: Array.from({ length: LINES }, (_, at) => `line ${at + 1}\r\n`).join(""),
  "stand-in": Array.from({ length: LINES }, (_, at) => `p line ${at + 1}\nn\n`).join(""),
};
/** A line on red, which the check finds in its pictures, and a title. */
const LATER = {
  real: "\u001b[41mwritten while hidden\u001b[0m\r\n\u001b]0;Hidden\u0007",
  "stand-in": "s bg=1\np written while hidden\ns\nn\nt Hidden\n",
};

type Engine = keyof typeof HISTORY;

//
// Style.
//

const Page = tiwi.view`
  w-full
  h-full
  flex-col
  bg-surface-1
`;

const Tabs = tiwi.view`
  flex-row
  gap-2
  p-2
`;

const Body = tiwi.view`
  flex-1
`;

//
// Component.
//

const send = (terminal: TerminalHandle, text: string) => void terminal.write(new TextEncoder().encode(text));
const taken = async () => "written" as const;
const nothing = () => {};
const refused = async () => false;

const App: FC = () => {
  const [shown, setShown] = useState<"first" | "second">("first");
  const [title, setTitle] = useState("First");
  const engine = useRef<Engine>(undefined);
  const first = useTerminal({
    onInput: taken,
    onBell: nothing,
    onTitleChange: said => {
      if (engine.current) {
        setTitle(said);
        return;
      }
      engine.current = said as Engine;
      console.error(`tt-engine: ${said}`);
      first.reset();
      send(first, HISTORY[engine.current]);
      first.goLive();
    },
  });
  const second = useTerminal({ onInput: taken, onBell: nothing, onTitleChange: nothing });

  useEffect(() => {
    send(first, ASKING);
    second.goLive();
  }, [first, second]);

  return (
    <Page>
      <Tabs>
        <Button testID="tab-first" onPress={() => setShown("first")}>{title}</Button>
        <Button testID="tab-second" onPress={() => setShown("second")}>Second</Button>
        <Button testID="print" onPress={() => send(first, LATER[engine.current!])}>Print</Button>
      </Tabs>
      <Body testID="body">
        <TerminalView key={shown} terminal={shown === "first" ? first : second} label="Terminal" testID={`terminal-${shown}`} onResize={taken} onInputRefused={nothing} onOpenLink={nothing} onConfirmPaste={refused} />
      </Body>
    </Page>
  );
};

render(<App />);
