// T2987. Environments over sample data: what Settings says while their software is on its way.
import { createContext, useContext, useEffect, useState, type FC } from "react";
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { Preview, Row, WindowContent, WindowFrame } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import type { DevelopmentEnvironment, EnvironmentSetup, SetupFailure } from "@rouge-kit/system/environments";
import { EnvironmentPage, type EnvironmentPageProps } from "./environmentPage.tsx";
import { useEnvironmentFolders } from "./useEnvironmentFolders.ts";
import { useEnvironmentLinks } from "./useEnvironmentLinks.ts";
import { useEnvironments } from "./useEnvironments.ts";
import { useProjectsFolder } from "./useProjectsFolder.ts";

//
// Constants.
//

const TOTAL = 320_000_000;
const IMAGE = "example/ubuntu:26.04";
// The fakes below never call a service.
const ENVIRONMENTS = {} as EnvironmentPageProps["environmentsService"];
const LINKS = {} as EnvironmentPageProps["linksService"];
const APPS = [
  { id: "code", name: "Visual Studio Code", isRunning: false, linked: ["development", "website"], hasRefused: false },
  { id: "zed", name: "Zed", isRunning: false, linked: ["development"], hasRefused: false },
];
const RUNNING: EnvironmentSetup = { kind: "fetching", received: 96_000_000, total: TOTAL };
const UNKNOWN_SIZE: EnvironmentSetup = { kind: "fetching", received: 48_000_000 };
const NO_NETWORK: EnvironmentSetup = { kind: "failed", reason: "noNetwork" };
const HELD: EnvironmentSetup & { readonly isMetered: boolean } = { kind: "waiting", isMetered: true };

const environment = (id: string, name: string, color: DevelopmentEnvironment["color"], setup: EnvironmentSetup): DevelopmentEnvironment => ({
  id, name, color, setup, image: IMAGE, folders: ["/home/ada/user/Projects"], state: "stopped", sessions: [], ended: [],
});

const LIST = [
  environment("development", "Development", "blue", RUNNING),
  environment("website", "Website", "green", NO_NETWORK),
  environment("tools", "Tools", "orange", HELD),
  environment("rust", "Rust", "purple", UNKNOWN_SIZE),
  environment("data", "Data", "teal", { kind: "ready" }),
];

// Whether the sample's network is gone. Only the entry that is about that says so.
const NetworkGone = createContext(false);

// A download moves on a little each second, and a press of Retry or Download Anyway starts one.
const sample = (start: readonly DevelopmentEnvironment[]): readonly Fake[] => [
  fake(useEnvironments, function useSampleEnvironments() {
    const [environments, setEnvironments] = useState(start);
    const isGone = useContext(NetworkGone);
    useEffect(() => {
      if (isGone || !environments.some(one => one.setup.kind === "fetching")) {
        return;
      }
      const timer = setTimeout(() => setEnvironments(list => list.map(one => {
        const { setup } = one;
        if (setup.kind !== "fetching") {
          return one;
        }
        const received = (setup.received ?? 0) + 4_000_000;
        return { ...one, setup: received >= (setup.total ?? TOTAL) ? { kind: "ready" } : { ...setup, received } };
      })), 1000);
      return () => clearTimeout(timer);
    }, [environments, isGone]);
    return {
      status: "ready", imagesStatus: "ready",
      environments: !isGone ? environments : environments.map(one => one.setup.kind === "fetching"
        ? { ...one, setup: { ...one.setup, isWaitingForNetwork: true } } : one),
      images: [{ id: "ubuntu", name: "Ubuntu 26.04", image: IMAGE, isDefault: true }],
      isSaving: false, problem: undefined, refusedFolder: undefined, restartNeeded: [],
      create: async () => undefined, rename: async () => false, setColor: () => {}, setFolders: () => {},
      refresh: () => {}, clearProblem: () => {},
      download: id => setEnvironments(list => list.map(one => one.id === id
        ? { ...one, setup: { kind: "fetching", received: 8_000_000, total: TOTAL } } : one)),
    };
  }),
  fake(useEnvironmentLinks, function useSampleLinks() {
    return {
      status: "ready", refusal: undefined, environments: start, apps: APPS, saving: undefined, problem: undefined,
      changeLink: () => {}, refresh: () => {},
    };
  }),
  fake(useProjectsFolder, function useSampleProjects() {
    return { isPending: false, path: "/home/ada/user/Projects" };
  }),
  fake(useEnvironmentFolders, function useSampleFolders() {
    return {
      home: "/home/ada", places: [{ kind: "projects", path: "/home/ada/user/Projects" }],
      canChoose: true, isChoosing: false, problem: undefined, choose: () => {},
    };
  }),
];

//
// Props.
//

interface SampleProps {
  readonly environments: readonly DevelopmentEnvironment[];
  readonly selected?: string;
}

//
// Style.
//

// The app's own page in a window.

const Windows = tiwi(Row)`
  gap-6
`;

//
// Component.
//

const Sample: FC<SampleProps> = props => {
  const { environments, selected } = props;
  return (
    <Preview>
      <Fakes fakes={sample(environments)}>
        <WindowFrame title="Settings" width={720} height={560}>
          <WindowContent>
            <EnvironmentPage environmentsService={ENVIRONMENTS} linksService={LINKS} defaultSelected={selected} />
          </WindowContent>
        </WindowFrame>
      </Fakes>
    </Preview>
  );
};

const FailedSample: FC = () => {
  const { reason } = useKnobs({ reason: knob<SetupFailure>("noNetwork", ["noNetwork", "diskFull", "notFound", "failed"]) });
  return <Sample key={reason} environments={[environment("development", "Development", "blue", { kind: "failed", reason })]}
    selected="development" />;
};

// The environment's page and the list, at the same moment.
const OfflineSample: FC = () => {
  const { network } = useKnobs({ network: knob<"gone" | "back">("gone", ["gone", "back"]) });
  return (
    <NetworkGone.Provider value={network === "gone"}>
      <Windows role="none">
        <Sample environments={[environment("development", "Development", "blue", RUNNING)]} selected="development" />
        <Sample environments={LIST} />
      </Windows>
    </NetworkGone.Provider>
  );
};

//
// Entries.
//

const page = { group: "Apps/Settings", size: [768, 608], padding: 24, background: "sunken" } as const;
const moving = { ...page, moving: true } as const;

export const DownloadList = entry("Downloads in the list", () => <Sample environments={LIST} />, moving);

export const Running = entry("Download running", () => (
  <Sample environments={[environment("development", "Development", "blue", RUNNING)]} selected="development" />
), moving);

export const UnknownSize = entry("Download of unknown size", () => (
  <Sample environments={[environment("development", "Development", "blue", UNKNOWN_SIZE)]} selected="development" />
), moving);

export const Failed = entry("Download failed", () => <FailedSample />, page);

export const Held = entry("Download on hold", () => (
  <Sample environments={[environment("development", "Development", "blue", HELD)]} selected="development" />
), page);

export const Offline = entry("Download waits for the network", () => <OfflineSample />,
  { group: "Apps/Settings", size: [1512, 608], padding: 24, background: "sunken", moving: true });
