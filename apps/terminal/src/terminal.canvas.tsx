// addon-features: terminal-engine
// The only terminal data in these entries is the scripted output below.
import { createContext, useContext, useEffect, useRef, useState, type FC } from "react";
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { Preview, Row, WindowContent, WindowFrame, useTerminal } from "@rouge-kit/components";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Shell } from "./shell.tsx";
import { useShell, type ShellData } from "./useShell.ts";
import type { WorkspaceSession } from "./layout.ts";
import { Terminal } from "./terminal.tsx";
import { useSessions, type Download, type SessionsController } from "./useSessions.ts";

//
// Constants.
//

const HOSTS = [{ id: "web", name: "Web", state: "running" }, { id: "rust", name: "Rust", state: "running" }] as const;
const TEST_RUN = { environment: "web", session: "check" };
const SESSIONS: readonly WorkspaceSession[] = [
  {
    id: "web:docs", environment: "web", title: "Documentation", activeTab: "docs",
    tabs: [{
      id: "docs", title: "Shell", activePane: "docs",
      columns: [{ id: "docs", panes: [{ environment: "web", session: "docs" }] }],
    }],
  },
  {
    id: "web:site", environment: "web", title: "Website", activeTab: "serve",
    tabs: [
      {
        id: "site", title: "Shell", activePane: "site",
        columns: [{ id: "site", panes: [{ environment: "web", session: "site" }] }],
      },
      {
        id: "serve", title: "Preview", activePane: "check",
        columns: [
          { id: "serve", panes: [{ environment: "web", session: "serve" }] },
          { id: "check", panes: [TEST_RUN, { environment: "web", session: "branch" }] },
        ],
      },
    ],
  },
  {
    id: "rust:tools", environment: "rust", title: "Tools", activeTab: "tools",
    tabs: [{
      id: "tools", title: "Shell", activePane: "tools",
      columns: [{ id: "tools", panes: [{ environment: "rust", session: "tools" }] }],
    }],
  },
];

const resize = async () => "written" as const;
const SAMPLE: readonly Fake[] = [
  fake(useSessions, function useSampleSessions() {
    const serial = useRef(0);
    return {
      environments: HOSTS, isBusy: false, refresh: () => {}, acknowledge: () => {}, save: () => {},
      create: (environment, done) => done({ environment, session: `pane-${++serial.current}` }),
    };
  }),
  fake(useShell, function useOutput(pair): ShellData {
    const terminal = useTerminal({ onInput: async () => "written", onTitleChange: () => {}, onBell: () => {} });
    useEffect(() => {
      const project = pair.environment === "development" ? "Projects" : pair.environment === "rust" ? "tools" : pair.session === "docs" ? "docs" : "site";
      const prompt = `\x1b[32m~/${project}\x1b[0m $ `;
      const output = pair.session === "docs" || pair.session === "site"
        ? [prompt + "git status --short", " \x1b[31mM\x1b[0m src/index.ts", "", prompt + "ls",
          "README.md   package.json   \x1b[34msrc\x1b[0m   \x1b[34mtest\x1b[0m   yarn.lock", "", prompt]
        : pair.session === "serve"
        ? [prompt + "yarn dev", "", "  \x1b[32mReady\x1b[0m in 240 ms", "", "  Local   http://localhost:5173/", "",
          "  10:42:31  GET /          \x1b[32m200\x1b[0m", "  10:42:32  GET /style.css  \x1b[32m200\x1b[0m"]
        : pair.session === "check"
        ? [prompt + "yarn test", "", "  \x1b[32m✓\x1b[0m navigation   8 tests", "  \x1b[32m✓\x1b[0m search       4 tests",
          "", "  \x1b[32m12 passed\x1b[0m  84 ms", "", prompt]
        : pair.session === "branch"
        ? [prompt + "git branch --show-current", "main", "", prompt]
        : pair.session === "tools"
        ? [prompt + "cargo check", "    \x1b[32mFinished\x1b[0m dev profile in 0.32s", "", prompt]
        : [prompt];
      terminal.reset();
      void terminal.write(new TextEncoder().encode(output.join("\r\n"))).then(terminal.goLive);
    }, [pair, terminal]);
    return { status: undefined, terminal, onResize: resize };
  }),
];

// A first account's one environment, with the download of its first shell at a standstill.
const downloading = (download: Download): readonly Fake[] => [
  fake(useSessions, function useSampleDownload() {
    return {
      environments: [{
        id: "development", name: "Development", state: "stopped", folders: ["/home/ada/Projects"], needsDownload: true,
      }],
      download, isBusy: false, refresh: () => {}, create: () => {}, acknowledge: () => {}, save: () => {},
    };
  }),
];

// T2987. A download that the system started by itself. It moves on a little each second, a press
// for a shell follows it, and the shell opens when it ends.
type Setup = NonNullable<SessionsController["environments"][number]["setup"]>;

const TOTAL = 320_000_000;

// Whether the sample's network is gone. Only the entry that is about that says so.
const NetworkGone = createContext(false);

const early = (start: Setup): readonly Fake[] => [
  ...SAMPLE,
  fake(useSessions, function useSampleEarlyDownload(): SessionsController {
    const [setup, setSetup] = useState(start);
    const isGone = useContext(NetworkGone);
    const [waiting, setWaiting] = useState<{ readonly done: Parameters<SessionsController["create"]>[1] }>();
    useEffect(() => {
      if (setup.kind !== "fetching" || isGone) {
        return;
      }
      const timer = setTimeout(() => {
        const received = (setup.received ?? 0) + 8_000_000;
        setSetup(received >= (setup.total ?? TOTAL) ? { kind: "ready" } : { ...setup, received });
      }, 1000);
      return () => clearTimeout(timer);
    }, [setup, isGone]);
    useEffect(() => {
      if (waiting && setup.kind === "ready") {
        setWaiting(undefined);
        waiting.done({ environment: "development", session: "pane-1" });
      }
    }, [waiting, setup]);
    const isFollowing = !!waiting && setup.kind === "fetching";
    // Kit has no field for it on this branch.
    const offline = { ...setup, isWaitingForNetwork: true };
    return {
      environments: [{
        id: "development", name: "Development", state: "stopped", folders: ["/home/ada/Projects"],
        needsDownload: setup.kind !== "ready",
        setup: isGone && setup.kind === "fetching" ? offline : setup,
      }],
      download: isFollowing
        ? { environment: "development", state: "fetching", received: setup.received, total: setup.total, isWaitingForNetwork: isGone }
        : undefined,
      isBusy: false,
      refresh: () => {},
      create: (_, done) => {
        if (setup.kind === "waiting" || setup.kind === "failed") {
          setSetup({ kind: "fetching", received: 8_000_000, total: TOTAL });
        }
        setWaiting({ done });
      },
      acknowledge: () => {},
      save: () => {},
    };
  }),
];

//
// Props.
//

interface SampleProps {
  readonly size: number;
}

//
// Style.
//

const Sizes = tiwi(Row)`
  gap-4
`;

//
// Component.
//

const Sample: FC<SampleProps> = props => {
  const { size } = props;
  const shell = useShell(TEST_RUN, undefined);
  return <Shell shell={shell} environment="Web" testID={`terminal-size-${size}`} textSize={size} focusRequest={0} />;
};

const OfflineSample: FC = () => {
  const { network } = useKnobs({ network: knob<"gone" | "back">("gone", ["gone", "back"]) });
  return (
    <Preview>
      <NetworkGone.Provider value={network === "gone"}>
        <Fakes fakes={early({ kind: "fetching", received: 96_000_000, total: TOTAL })}>
          <Terminal />
        </Fakes>
      </NetworkGone.Provider>
    </Preview>
  );
};

//
// Entries.
//

export const First = entry("First shell", () => (
  <Preview>
    <Fakes fakes={SAMPLE}>
      <Terminal defaultLayout={{ sessions: SESSIONS, selected: "web:docs" }} />
    </Fakes>
  </Preview>
), { group: "Apps/Terminal", size: [848, 568], padding: 24, background: "sunken" });

export const Restored = entry("Restored session", () => (
  <Preview>
    <Fakes fakes={SAMPLE}>
      <Terminal defaultLayout={{ sessions: SESSIONS, selected: "web:site" }} />
    </Fakes>
  </Preview>
), { group: "Apps/Terminal", size: [848, 568], padding: 24, background: "sunken" });

export const Switch = entry("Switch sessions", () => (
  <Preview>
    <Fakes fakes={SAMPLE}>
      <Terminal defaultLayout={{ sessions: SESSIONS, selected: "web:site" }} isInitiallyOpen />
    </Fakes>
  </Preview>
), { group: "Apps/Terminal", size: [848, 568], padding: 24, background: "sunken" });

export const TextSize = entry("Text size", () => (
  <Preview>
    <Fakes fakes={SAMPLE}>
      <Sizes role="none">
        {[12, 11].map(size => (
          <WindowFrame key={size} title={`${size} pt`} layout="unified" width={392} height={216}>
            <WindowContent isAlone>
              <Sample size={size} />
            </WindowContent>
          </WindowFrame>
        ))}
      </Sizes>
    </Fakes>
  </Preview>
), { group: "Apps/Terminal", size: [848, 264], padding: 24, background: "sunken" });

export const FirstDownload = entry("First download", () => (
  <Preview>
    <Fakes fakes={downloading({ environment: "development", state: "fetching", received: 96_000_000, total: 320_000_000 })}>
      <Terminal />
    </Fakes>
  </Preview>
), { group: "Apps/Terminal", size: [848, 568], padding: 24, background: "sunken", moving: ["terminal-download"] });

export const UnknownSize = entry("Unknown size", () => (
  <Preview>
    <Fakes fakes={downloading({ environment: "development", state: "fetching", received: 48_000_000 })}>
      <Terminal />
    </Fakes>
  </Preview>
), { group: "Apps/Terminal", size: [848, 568], padding: 24, background: "sunken", moving: ["terminal-download"] });

export const RetryDownload = entry("Retry download", () => (
  <Preview>
    <Fakes fakes={downloading({ environment: "development", state: "failed", reason: "network" })}>
      <Terminal />
    </Fakes>
  </Preview>
), { group: "Apps/Terminal", size: [848, 568], padding: 24, background: "sunken" });

export const EarlyDownload = entry("Download already running", () => (
  <Preview>
    <Fakes fakes={early({ kind: "fetching", received: 96_000_000, total: TOTAL })}>
      <Terminal />
    </Fakes>
  </Preview>
), { group: "Apps/Terminal", size: [848, 568], padding: 24, background: "sunken", moving: true });

export const EarlyUnknownSize = entry("Running download of unknown size", () => (
  <Preview>
    <Fakes fakes={early({ kind: "fetching", received: 48_000_000 })}>
      <Terminal />
    </Fakes>
  </Preview>
), { group: "Apps/Terminal", size: [848, 568], padding: 24, background: "sunken", moving: true });

export const EarlyFailure = entry("Failed before a press", () => (
  <Preview>
    <Fakes fakes={early({ kind: "failed", reason: "noNetwork" })}>
      <Terminal />
    </Fakes>
  </Preview>
), { group: "Apps/Terminal", size: [848, 568], padding: 24, background: "sunken" });

export const EarlyHold = entry("On hold before a press", () => (
  <Preview>
    <Fakes fakes={early({ kind: "waiting", isMetered: true })}>
      <Terminal />
    </Fakes>
  </Preview>
), { group: "Apps/Terminal", size: [848, 568], padding: 24, background: "sunken" });

export const EarlyOffline = entry("Download waits for the network", () => <OfflineSample />,
  { group: "Apps/Terminal", size: [848, 568], padding: 24, background: "sunken", moving: true });
