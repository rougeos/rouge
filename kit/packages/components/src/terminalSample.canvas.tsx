// TerminalView over the scripted stand-in: letters, the styles a program can ask for, the theme's
// colors, wide letters, combining marks and lines that wrap. The script is the stand-in's own
// (kit_core::terminal::stand_in), not escape codes: no terminal engine runs here.
//
// "Terminal panels" is a terminal on a window's content panels (T2815), one and a split pair, in a
// light and a dark window.
import { entry } from "@rouge-kit/canvas";
import { Column, Preview, Row, SplitView, WindowContent, WindowFrame } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { useEffect, type FC } from "react";
import { TerminalView } from "./terminalView.tsx";
import { useTerminal } from "./useTerminal.ts";

//
// Constants.
//

const NAMED = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15];

const SCRIPT = [
  "s bold fg=2", "p dev@rouge", "s", "p :", "s fg=4", "p ~/project", "s", "p $ ls --color", "n",
  "s bold fg=4", "p src/  docs/", "s fg=2", "p   run.sh", "s", "p   README.md", "n",
  "n",
  "s bold", "p bold ", "s italic", "p italic ", "s dim", "p dim ", "s inverse", "p inverse", "s", "p  ", "s struck", "p struck", "s", "p  ", "s hidden", "p hidden", "s", "p |", "n",
  "s under=single", "p single", "s", "p  ", "s under=double", "p double", "s", "p  ", "s under=curly ul=1", "p curly", "s", "p  ", "s under=dotted", "p dotted", "s", "p  ", "s under=dashed ul=#3b82f6", "p dashed", "s", "n",
  "n",
  ...NAMED.flatMap(n => [`s fg=${n}`, "p ██"]), "s", "n",
  ...NAMED.flatMap(n => [`s bg=${n}`, "p   "]), "s", "n",
  "s fg=#ffffff bg=#c2410c", "p  24-bit ", "s", "p  ", "s fg=208", "p 256 colors ", "s bg=57 fg=231", "p  cube ", "s bg=240", "p  gray ", "s", "n",
  "n",
  "p wide:  世界こんにちは 한글 |", "n",
  "p cells: abcdefghijklmnopqr |", "n",
  "p marks: e\u0301 a\u030a n\u0303 o\u0308\u0304 | emoji: 🌍 👍🏽 👨‍👩‍👧 |", "n",
  "s under=curly ul=1", "p 世界 wide and underlined", "s", "n",
  "p ┌──────────┬───────┐", "n",
  "p │ box      │ lines │", "n",
  "p └──────────┴───────┘", "n",
  "p a line longer than the screen is wide runs on into the next row, where a reader reads it as one line", "n",
  "s fg=2", "p $ ", "s", "",
].join("\n");

const APPEARANCES = ["light", "dark"] as const;

//
// Props.
//

interface SessionProps {
  /** What the view holds, said before the text, so that it wraps where the view ends. */
  readonly columns: number;
  readonly rows: number;
  readonly testID: string;
}

//
// Style.
//

const Appearances = tiwi(Column)`
  gap-8
`;

const Windows = tiwi(Row)`
  gap-8
  p-6
  bg-surface-2
`;

const Screen = tiwi.view`
  w-[480px]
  h-[420px]
  overflow-hidden
  rounded-lg
  border
`;

//
// Component.
//

const Session: FC<SessionProps> = props => {
  const { columns, rows, testID } = props;
  const terminal = useTerminal({ onInput: async () => "written", onTitleChange: () => {}, onBell: () => {} });

  useEffect(() => {
    terminal.setSize({ columns, rows });
    void terminal.write(new TextEncoder().encode(SCRIPT));
    terminal.goLive();
  }, [terminal, columns, rows]);

  return (
    <TerminalView
      terminal={terminal}
      label="Terminal"
      testID={testID}
      onResize={async () => "written"}
      onInputRefused={() => {}}
      onOpenLink={() => {}}
      onConfirmPaste={async () => false}
    />
  );
};

export const TerminalSample: FC = () => (
  <Screen>
    <Session columns={58} rows={22} testID="terminal" />
  </Screen>
);

const TerminalPanels: FC = () => (
  <Appearances>
    {APPEARANCES.map(appearance => (
      <Windows key={appearance} appearance={appearance}>
        <WindowFrame title="One panel" layout="unified" width={480} height={440}>
          <WindowContent isAlone>
            <Session columns={56} rows={21} testID={`one-${appearance}`} />
          </WindowContent>
        </WindowFrame>
        <WindowFrame title="Split" layout="unified" width={640} height={440}>
          <SplitView
            panes={[
              { id: "first", label: "First", minWidth: 160, content: <Session columns={36} rows={21} testID={`first-${appearance}`} /> },
              { id: "second", label: "Second", width: 308, minWidth: 160, content: <Session columns={36} rows={21} testID={`second-${appearance}`} /> },
            ]}
            onResize={() => {}}
            onCollapsedChange={() => {}}
          />
        </WindowFrame>
      </Windows>
    ))}
  </Appearances>
);

//
// Entries.
//

export const Terminal = entry("Terminal", () => (
  <Preview>
    <TerminalSample />
  </Preview>
), { group: "Components/Terminal", size: "content" });

export const TerminalOnPanels = entry("Terminal panels", () => (
  <Preview>
    <TerminalPanels />
  </Preview>
), { group: "Components/Terminal", size: "content" });
