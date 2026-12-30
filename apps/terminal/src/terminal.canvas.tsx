// addon-features: terminal-engine
import { useEffect } from "react";
import { entry } from "@rouge-kit/canvas";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { Terminal } from "./terminal.tsx";
import { useSessionPicker, type SessionPickerController } from "./useSessionPicker.ts";
import { useShell, type ShellData } from "./useShell.ts";

//
// Constants.
//

const WORK = { pair: { environment: "work", session: "site" }, environment: "Web", name: "Documentation" };
const SAMPLE: readonly Fake[] = [
  fake(useSessionPicker, function useChoices(onOpen): SessionPickerController {
    return {
      environments: [
        {
          id: "work", name: "Web", state: "running", folders: ["Projects"], ended: [],
          sessions: [{ id: "site", name: "Documentation", windows: 0 }],
        },
        { id: "tools", name: "Rust", state: "stopped", folders: ["Tools"], sessions: [], ended: [] },
      ],
      isLoading: false,
      problem: undefined,
      starting: undefined,
      refresh: () => {},
      resume: pair => onOpen(pair, WORK.environment, WORK.name),
      start: environment => onOpen({ environment, session: "new" }, environment === "work" ? "Web" : "Rust"),
    };
  }),
  fake(useShell, function useOutput(pair, terminal): ShellData {
    useEffect(() => {
      const project = pair.environment === "work" ? "docs" : "tools";
      const prompt = `\x1b[32m~/${project}\x1b[0m $ `;
      const output = pair.session === "site"
        ? [prompt + "git status --short", " \x1b[31mM\x1b[0m src/index.ts", "", prompt + "ls",
          "README.md   package.json   \x1b[34msrc\x1b[0m   \x1b[34mtest\x1b[0m   yarn.lock", "", prompt]
        : [prompt];
      terminal.reset();
      terminal.setSize({ columns: 80, rows: 24 });
      void terminal.write(new TextEncoder().encode(output.join("\r\n"))).then(terminal.goLive);
    }, [pair, terminal]);
    return { status: undefined, onInput: async () => "written", onResize: async () => "written" };
  }),
];

//
// Entries.
//

export const Sessions = entry("Choose a session", () => (
  <Fakes fakes={SAMPLE}>
    <Terminal />
  </Fakes>
), { group: "Apps/Terminal", size: [848, 568], padding: 24, background: "sunken" });

export const Running = entry("Running shell", () => (
  <Fakes fakes={SAMPLE}>
    <Terminal defaultChoice={WORK} />
  </Fakes>
), { group: "Apps/Terminal", size: [848, 568], padding: 24, background: "sunken" });
