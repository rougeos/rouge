// addon-features: terminal-engine
// An app's own settings inside Settings (T3109, D578), Terminal's text size first. Sample data: no
// app is asked and nothing is saved. The shell is the Terminal app's own, over scripted output.
import { useEffect, useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Row, useTerminal, WindowContent, WindowFrame } from "@rouge-kit/components";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Shell } from "../../../../apps/terminal/src/shell.tsx";
import { useShell, type ShellData } from "../../../../apps/terminal/src/useShell.ts";
import { Settings } from "./settings.tsx";
import { useAppSettings } from "./useAppSettings.ts";

//
// Constants.
//

const GROUP = "Prototypes/Settings";

const PAIR = { group: GROUP, size: [1728, 728], padding: 24, background: "sunken" } as const;
const ONE = { group: GROUP, size: [868, 728], padding: 24, background: "sunken" } as const;

const TERMINAL = { area: "apps", thing: "apps", app: "terminal" } as const;

const PROMPT = "\x1b[32m~/site\x1b[0m $ ";

const OUTPUT = [PROMPT + "git status --short", " \x1b[31mM\x1b[0m src/index.ts", "", PROMPT + "ls",
  "README.md   package.json   \x1b[34msrc\x1b[0m   \x1b[34mtest\x1b[0m   yarn.lock", "", PROMPT + "yarn test", "",
  "  \x1b[32m✓\x1b[0m navigation   8 tests", "  \x1b[32m✓\x1b[0m search       4 tests", "",
  "  \x1b[32m12 passed\x1b[0m  84 ms", "", PROMPT].join("\r\n");

const SHELL: readonly Fake[] = [
  fake(useShell, function useOutput(): ShellData {
    const terminal = useTerminal({ onInput: async () => "written", onTitleChange: () => {}, onBell: () => {} });
    useEffect(() => {
      terminal.reset();
      void terminal.write(new TextEncoder().encode(OUTPUT)).then(terminal.goLive);
    }, [terminal]);
    return { status: undefined, isLive: true, terminal, onResize: async () => "written" };
  }),
];

const NOT_YET: readonly Fake[] = [fake(useAppSettings, () => ({ status: "loading", retry: () => {} }))];

// Try Again reads them.
const UNREADABLE: readonly Fake[] = [
  fake(useAppSettings, function useUnreadable() {
    const [isRead, setIsRead] = useState(false);
    return { status: isRead ? "ready" : "unreadable", retry: () => setIsRead(true) };
  }),
];

//
// Props.
//

interface SessionProps {
  readonly size: number;
}

//
// Style.
//

const Windows = tiwi(Row)`
  items-start
  gap-6
`;

//
// Component.
//

const Session: FC<SessionProps> = props => {
  const { size } = props;
  const shell = useShell({ environment: "web", session: "site" }, undefined);
  return <Shell shell={shell} environment="Web" testID="app-settings-shell" textSize={size} focusRequest={0} />;
};

const TryIt: FC = () => {
  const [size, setSize] = useState(11);
  return (
    <Windows role="none">
      <Settings structure="rooms" initialPlace={TERMINAL} width={820} height={640} testID="app-settings"
        onValueChange={(id, value) => { if (id === "terminal.textSize") { setSize(parseInt(String(value), 10)); } }} />
      <WindowFrame title="Terminal" layout="unified" width={440} height={400}>
        <WindowContent isAlone>
          <Fakes fakes={SHELL}><Session size={size} /></Fakes>
        </WindowContent>
      </WindowFrame>
    </Windows>
  );
};

//
// Entries.
//

export const Try = entry("App settings: Try it", () => <TryIt />, { group: GROUP, size: [1332, 688], padding: 24, background: "sunken" });

export const TerminalPage = entry("App settings: Terminal’s page", () => (
  <Settings structure="rooms" initialPlace={TERMINAL} width={820} height={680} testID="app-settings-page" />
), ONE);

export const Without = entry("App settings: an app without any", () => (
  <Settings structure="rooms" initialPlace={{ area: "apps", thing: "apps", app: "notes" }} width={820} height={680} testID="app-settings-without" />
), ONE);

export const NotYet = entry("App settings: before the value is known", () => (
  <Windows role="none">
    <Fakes fakes={NOT_YET}><Settings structure="rooms" initialPlace={TERMINAL} width={820} height={680} testID="app-settings-before" /></Fakes>
    <Settings structure="rooms" initialPlace={TERMINAL} width={820} height={680} testID="app-settings-after" />
  </Windows>
), PAIR);

export const Unreadable = entry("App settings: cannot be read", () => (
  <Fakes fakes={UNREADABLE}><Settings structure="rooms" initialPlace={TERMINAL} width={820} height={680} testID="app-settings-unreadable" /></Fakes>
), ONE);

export const Found = entry("App settings: search for “text size”", () => (
  <Windows role="none">
    <Settings structure="rooms" initialQuery="text size" width={820} height={680} testID="app-settings-search" />
    <Settings structure="rooms" initialPlace={TERMINAL} initialMark="terminal.textSize" width={820} height={680} testID="app-settings-found" />
  </Windows>
), PAIR);
