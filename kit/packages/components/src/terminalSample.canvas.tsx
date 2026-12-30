// TerminalView over the scripted stand-in: letters, the styles a program can ask for, the theme's
// colors, wide letters, combining marks and lines that wrap. The script is the stand-in's own
// (kit_core::terminal::stand_in), not escape codes: no terminal engine runs here.
import { entry } from "@rouge-kit/canvas";
import { Preview } from "@rouge-kit/components";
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

//
// Style.
//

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

export const TerminalSample: FC = () => {
  const terminal = useTerminal();

  useEffect(() => {
    // What the box holds, said before the text, so that it wraps where the view ends.
    terminal.setSize({ columns: 58, rows: 22 });
    void terminal.write(new TextEncoder().encode(SCRIPT));
    terminal.goLive();
  }, [terminal]);

  return (
    <Screen>
      <TerminalView
        terminal={terminal}
        label="Terminal"
        testID="terminal"
        onInput={async () => "written"}
        onResize={async () => "written"}
        onInputRefused={() => {}}
        onTitleChange={() => {}}
        onBell={() => {}}
        onOpenLink={() => {}}
      />
    </Screen>
  );
};

//
// Entries.
//

export const Terminal = entry("Terminal", () => (
  <Preview>
    <TerminalSample />
  </Preview>
), { group: "Components/Terminal", size: "content" });
