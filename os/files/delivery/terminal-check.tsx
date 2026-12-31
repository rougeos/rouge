// TEST only (task T2811): the TEST app shows this instead of its own window while its data folder
// holds the file `terminal-check` (os/elements/delivery/test-app.bst puts it there), so that test
// DL1 sees the framework's terminal control at work in the installed app. What the person types
// goes to a real program, a shell reading a pipe, which writes the line to `typed` and answers with
// escape codes that fill the screen red. A module built without the terminal's engine sends no
// keys and reads no escape codes.
import { spawn } from "node:child_process";
import { existsSync, writeFileSync } from "node:fs";
import { join } from "node:path";
import { useEffect, useRef, type FC } from "react";
import { Column, TerminalView, useTerminal, WindowFrame } from "@rouge-kit/components";
import { appFolders } from "@rouge-kit/system";

const data = appFolders().data!;

export const isTerminalCheck = existsSync(join(data, "terminal-check"));

const PROGRAM = String.raw`IFS= read -r -d $'\r' line; printf %s "$line" > typed; printf '\033[41m\033[2J'; exec sleep 600`;

export const TerminalCheck: FC = () => {
  const terminal = useTerminal();
  const input = useRef<NodeJS.WritableStream | undefined>(undefined);

  useEffect(() => {
    const program = spawn("/usr/bin/bash", ["-c", PROGRAM], { cwd: data, stdio: ["pipe", "pipe", "inherit"] });
    input.current = program.stdin;
    program.stdout.on("data", (bytes: Buffer) => void terminal.write(bytes));
    terminal.goLive();
    writeFileSync(join(data, "ready"), "ready");
    return () => void program.kill();
  }, [terminal]);

  return (
    <WindowFrame title="Terminal check" isAppWindow testID="terminal-check">
      <Column className="flex-1">
        <TerminalView
          terminal={terminal}
          label="Terminal check"
          onInput={async bytes => {
            input.current?.write(bytes);
            return "written";
          }}
          onResize={async () => "written"}
          onInputRefused={() => {}}
          onTitleChange={() => {}}
          onBell={() => {}}
          onOpenLink={() => {}}
        />
      </Column>
    </WindowFrame>
  );
};
