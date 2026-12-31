// addon-features: terminal-engine
// TerminalView over the terminal's engine: what a program writes, as its escape codes. It needs a module
// with the engine; the stand-in would show the codes as text.
import { entry } from "@rouge-kit/canvas";
import { Preview } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { useEffect, type FC } from "react";
import { TerminalView } from "./terminalView.tsx";
import { useTerminal } from "./useTerminal.ts";

//
// Constants.
//

const E = "\u001b[";

const OUTPUT = [
  `${E}1;32mdev@rouge${E}0m:${E}34m~/project${E}0m$ ls --color`,
  `${E}1;34msrc/  docs/  ${E}32mrun.sh${E}0m  README.md`,
  "",
  `${E}1mbold ${E}0;3mitalic ${E}0;2mdim ${E}0;7minverse${E}0m ${E}9mstruck${E}0m ${E}4msingle${E}0m ${E}4:3mcurly${E}0m`,
  [0, 1, 2, 3, 4, 5, 6, 7].map(n => `${E}4${n}m   `).join("") + `${E}0m`,
  `${E}38;2;255;255;255;48;2;194;65;12m 24-bit ${E}0m ${E}38;5;208m256 colors${E}0m`,
  "wide: 世界こんにちは 한글 |",
  "marks: e\u0301 a\u030a n\u0303 | emoji: 🌍 👍🏽 |",
  "┌──────────┬───────┐",
  "│ box      │ lines │",
  "└──────────┴───────┘",
  "a line longer than the screen is wide runs on into the next row, where a reader reads it as one line",
  `${E}32m$ ${E}0m`,
].join("\r\n");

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

export const TerminalOutputSample: FC = () => {
  const terminal = useTerminal({ onInput: async () => "written", onTitleChange: () => {}, onBell: () => {} });

  useEffect(() => {
    // What the box holds, said before the text, so that it wraps where the view ends.
    terminal.setSize({ columns: 58, rows: 22 });
    void terminal.write(new TextEncoder().encode(OUTPUT));
    terminal.goLive();
  }, [terminal]);

  return (
    <Screen>
      <TerminalView
        terminal={terminal}
        label="Terminal"
        testID="terminal"
        onResize={async () => "written"}
        onInputRefused={() => {}}
        onOpenLink={() => {}}
        onConfirmPaste={async () => false}
      />
    </Screen>
  );
};

//
// Entries.
//

export const TerminalOutput = entry("Terminal output", () => (
  <Preview>
    <TerminalOutputSample />
  </Preview>
), { group: "Components/Terminal", size: "content" });
