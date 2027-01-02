// addon-features: terminal-engine
// The mark on a tab while something works in it (T3159). Nothing runs: what each shell does is set
// by the controls above the window, and its output is written here.
import { createContext, useContext, useEffect, useRef, useState, type FC, type ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import {
  Button, Column, Preview, Row, SegmentedControl, Switch, Tabs, Toolbar, WindowFrame, useTerminal, type TabItem,
} from "@rouge-kit/components";
import { terminal } from "@rouge-kit/icons";
import { fake, Fakes, realOf, useIsMotionReduced, type Fake } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { BusyMark, useBusyLook, type BusyLook } from "./busyMark.tsx";
import type { Tab, WorkspaceSession } from "./layout.ts";
import { Terminal } from "./terminal.tsx";
import { useIsBusy } from "./useIsBusy.ts";
import { useSessions } from "./useSessions.ts";
import { useShell, type ShellData } from "./useShell.ts";

//
// Types.
//

/** `waiting`: an agent that asked the person something. It does not work. */
type Doing = "rest" | "command" | "agent" | "waiting";

interface Controlled {
  readonly id: string;
  readonly title: string;
}

//
// Constants.
//

const ENVIRONMENT = "web";
const PROMPT = "\x1b[32m~/site\x1b[0m $ ";

// The last is the right pane of the tab "Server", whose left one rests.
const SHELLS: readonly Controlled[] = [
  { id: "shell", title: "Shell" },
  { id: "build", title: "Build" },
  { id: "agent", title: "Agent" },
  { id: "log", title: "Server (right pane)" },
];
const DOING: { value: Doing; label: string }[] = [
  { value: "rest", label: "At Rest" }, { value: "command", label: "Command" },
  { value: "agent", label: "Agent" }, { value: "waiting", label: "Agent Waits" },
];
const LOOKS: { value: BusyLook; label: string }[] = [{ value: "dot", label: "Dot" }, { value: "ring", label: "Ring" }];

// As each shell would look: some lines of before, then what it does now.
const BEFORE = [
  PROMPT + "ls", "README.md   package.json   \x1b[34msrc\x1b[0m   \x1b[34mtest\x1b[0m   yarn.lock", "",
  PROMPT + "git status --short", " \x1b[31mM\x1b[0m src/header.ts", " \x1b[31mM\x1b[0m src/index.ts", "",
];
const OUTPUT: Record<Doing, readonly string[]> = {
  rest: [...BEFORE, PROMPT],
  command: [
    ...BEFORE, PROMPT + "yarn build", "", "  Bundling 214 modules", "  \x1b[32m✓\x1b[0m styles      38 files",
    "  \x1b[32m✓\x1b[0m pages       12 files", "  Writing images…", "",
  ],
  agent: [
    ...BEFORE, PROMPT + "agent", "", "\x1b[1m> Make the header smaller on phones\x1b[0m", "",
    "  I’ll look at how the header sets its height first.", "", "  \x1b[32m●\x1b[0m Read src/header.ts", "  \x1b[32m●\x1b[0m Read src/header.css", "",
    "  \x1b[2mThinking…\x1b[0m", "",
  ],
  waiting: [
    ...BEFORE, PROMPT + "agent", "", "\x1b[1m> Make the header smaller on phones\x1b[0m", "",
    "  The header is 48 points tall on phones now.", "", "  May I run \x1b[1myarn test\x1b[0m?", "", "  1. Yes", "  2. No", "",
  ],
};

const resize = async () => "written" as const;

const DoingContext = createContext<Readonly<Record<string, Doing>>>({});

const isWorking = (doing: Doing) => doing === "command" || doing === "agent";

const pane = (session: string) => ({ environment: ENVIRONMENT, session });
const tabOf = (id: string, title: string): Tab => ({ id, title, activePane: id, columns: [{ id, panes: [pane(id)] }] });
const sessionOf = (tabs: readonly Tab[], activeTab: string): WorkspaceSession => ({
  id: `${ENVIRONMENT}:${tabs[0].id}`, environment: ENVIRONMENT, title: "Website", activeTab, tabs,
});

const WORKSPACE = sessionOf([
  tabOf("shell", "Shell"),
  tabOf("build", "Build"),
  tabOf("agent", "Agent"),
  { id: "server", title: "Server", activePane: "server", columns: [{ id: "server", panes: [pane("server")] }, { id: "log", panes: [pane("log")] }] },
], "shell");
const MANY = sessionOf(Array.from({ length: 12 }, (_, i) => tabOf(`many-${i + 1}`, i % 4 ? `Shell ${i + 1}` : "Server logs for staging")), "many-2");
const MANY_DOING = { "many-1": "command", "many-2": "agent", "many-4": "command", "many-5": "command", "many-9": "agent" } as const;
const ONE = sessionOf([tabOf("one", "Shell")], "one");

const SAMPLE: readonly Fake[] = [
  fake(useSessions, function useSampleSessions() {
    const serial = useRef(0);
    return {
      environments: [{ id: ENVIRONMENT, name: "Web", state: "running" }],
      isBusy: false, refresh: () => {}, acknowledge: () => {}, save: () => {},
      create: (environment, done) => done({ environment, session: `new-${++serial.current}` }),
    };
  }),
  fake(useShell, function useSampleShell(pair): ShellData {
    const doing = useContext(DoingContext)[pair.session] ?? "rest";
    const shell = useTerminal({ onInput: async () => "written", onTitleChange: () => {}, onBell: () => {} });
    useEffect(() => {
      shell.reset();
      void shell.write(new TextEncoder().encode(OUTPUT[doing].join("\r\n"))).then(shell.goLive);
    }, [shell, doing]);
    return { status: undefined, isLive: true, isActive: isWorking(doing), terminal: shell, onResize: resize };
  }),
];

// A still is drawn as it comes to rest: no second to wait for.
const AT_ONCE = fake(useIsBusy, isActive => isActive);
const STILL = fake(useIsMotionReduced, () => true);
const RING = fake(useBusyLook, () => "ring");

//
// Props.
//

interface StillProps {
  readonly session: WorkspaceSession;
  readonly doing: Readonly<Record<string, Doing>>;
}

interface CaseProps {
  readonly name: string;
  readonly tabs: readonly TabItem[];
  readonly selected?: string;
  readonly isInactive?: boolean;
  readonly isLone?: boolean;
  readonly children?: ReactNode;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-3
  p-4
  items-start
`;

const Line = tiwi(Row)`
  items-center
  gap-5
`;

const Group = tiwi(Row)`
  items-center
  gap-2
`;

const Grid = tiwi(Row)`
  flex-wrap
  gap-3
`;

const Name = tiwi.text`
  w-28
  text-xs
  text-secondary
`;

const Cases = tiwi(Column)`
  gap-2
  p-4
`;

const CaseName = tiwi.text`
  w-60
  text-xs
  text-secondary
  whitespace-normal
`;

// The proposal beside the mark, in the still only.
const WaitingDot = tiwi.view`
  size-1.5
  rounded-full
  ring-[1.5px]
  ring-accent
`;

//
// Component.
//

const TryIt: FC = () => {
  const [doing, setDoing] = useState<Record<string, Doing>>({ shell: "rest", build: "command", agent: "agent", log: "rest" });
  const [look, setLook] = useState<BusyLook>("dot");
  const [isReduced, setReduced] = useState(false);
  const [isShort, setShort] = useState(false);
  const set = (id: string, next: Doing) => setDoing(all => ({ ...all, [id]: next }));
  // In the first tab, so that the others stay as they were set.
  const runFor = (ms: number) => {
    setShort(true);
    set("shell", "command");
    setTimeout(() => {
      set("shell", "rest");
      setShort(false);
    }, ms);
  };

  return (
    <Page role="none">
      <Grid role="group" aria-label="What each shell does">
        {SHELLS.map(({ id, title }) => (
          <Group key={id} role="none">
            <Name>{title}</Name>
            <SegmentedControl label={title} size="small" options={DOING} value={doing[id]} testID={`busy-set-${id}`} onChange={next => set(id, next)} />
          </Group>
        ))}
      </Grid>
      <Line role="none">
        <Group role="none">
          {[300, 900, 1200, 4000].map(ms => (
            <Button key={ms} size="small" isDisabled={isShort} testID={`busy-run-${ms}`} onPress={() => runFor(ms)}>{`Run for ${ms / 1000} s in Shell`}</Button>
          ))}
        </Group>
      </Line>
      <Line role="none">
        <SegmentedControl label="Mark" size="small" options={LOOKS} value={look} testID="busy-look" onChange={setLook} />
        <Switch isChecked={isReduced} testID="busy-reduced" onChange={setReduced}>Reduce Motion</Switch>
      </Line>
      <Fakes fakes={[
        ...SAMPLE, fake(useBusyLook, () => look),
        fake(useIsMotionReduced, function useSetMotionReduced() {
          const isSet = realOf(useIsMotionReduced)();
          return isReduced || isSet;
        }),
      ]}>
        <DoingContext.Provider value={doing}>
          <Terminal defaultLayout={{ sessions: [WORKSPACE], selected: WORKSPACE.id }} />
        </DoingContext.Provider>
      </Fakes>
    </Page>
  );
};

const InWindow: FC<StillProps> = props => {
  const { session, doing } = props;

  return (
    <Fakes fakes={[...SAMPLE, AT_ONCE, STILL]}>
      <DoingContext.Provider value={doing}>
        <Terminal defaultLayout={{ sessions: [session], selected: session.id }} />
      </DoingContext.Provider>
    </Fakes>
  );
};

const Case: FC<CaseProps> = props => {
  const { name, tabs, selected = tabs[0].id, isInactive, isLone } = props;

  return (
    <Group role="none">
      <CaseName>{name}</CaseName>
      <WindowFrame title="Terminal" layout="unified" width={540} height={44} isActive={!isInactive} toolbar={
        <Toolbar label="Terminal">
          <Tabs label="Tabs" tabs={tabs} selected={selected} onSelect={() => {}} onClose={isLone ? undefined : () => {}} onNew={() => {}} />
        </Toolbar>
      } />
    </Group>
  );
};

const AllCases: FC = () => {
  const rest = (id: string, title: string): TabItem => ({ id, title, icon: terminal });
  const busy = (id: string, title: string): TabItem => ({ ...rest(id, title), trailing: <BusyMark />, description: "Busy" });
  const shell = rest("shell", "Shell");

  return (
    <Cases role="none">
      <Fakes fakes={[STILL]}>
        <Case name="At rest" tabs={[shell, rest("build", "Build"), rest("agent", "Agent")]} />
        <Case name="A command, in a tab behind" tabs={[shell, busy("build", "Build"), rest("agent", "Agent")]} />
        <Case name="A command, in the tab in front" tabs={[busy("build", "Build"), shell, rest("agent", "Agent")]} />
        <Case name="An agent at work: the same mark" tabs={[shell, rest("build", "Build"), busy("agent", "Agent")]} />
        <Case name="One of a tab’s two panes: the same mark" tabs={[shell, busy("server", "Server")]} />
        <Case name="All of them" tabs={[busy("shell", "Shell"), busy("build", "Build"), busy("agent", "Agent")]} />
        <Case name="Long names" tabs={[busy("a", "Server logs for the staging environment"), busy("b", "Server logs for the staging environment"), rest("c", "Server logs for the staging environment")]} />
        <Case name="A window behind" isInactive tabs={[busy("shell", "Shell"), busy("build", "Build"), rest("agent", "Agent")]} />
        <Case name="One tab, with no close button" isLone tabs={[busy("shell", "Shell")]} />
      </Fakes>
      <Fakes fakes={[STILL, RING]}>
        <Case name="The other look: the library’s ring" tabs={[busy("shell", "Shell"), busy("build", "Build"), rest("agent", "Agent")]} />
      </Fakes>
      <Fakes fakes={[STILL]}>
        <Case name="A proposal, not asked for: an agent waits for you (the third tab)" tabs={[shell, busy("build", "Build"), { ...rest("agent", "Agent"), trailing: <WaitingDot role="none" />, description: "Waiting for You" }]} />
      </Fakes>
    </Cases>
  );
};

//
// Entries.
//

const GROUP = "Apps/Terminal";

export const Try = entry("Busy tabs: Try it", () => <Preview><TryIt /></Preview>,
  { group: GROUP, size: [848, 700], padding: 8, background: "sunken", moving: true });

export const EveryCase = entry("Busy tabs: every case", () => <Preview><AllCases /></Preview>,
  { group: GROUP, size: "content", background: "sunken" });

export const ManyTabs = entry("Busy tabs: many narrow tabs", () => <Preview><InWindow session={MANY} doing={MANY_DOING} /></Preview>,
  { group: GROUP, size: [848, 568], padding: 24, background: "sunken" });

export const OneTab = entry("Busy tabs: one tab", () => <Preview><InWindow session={ONE} doing={{ one: "command" }} /></Preview>,
  { group: GROUP, size: [848, 568], padding: 24, background: "sunken" });
