// T2987, T3016. Environments over sample data: what Settings says while their software is on its way,
// and while what runs in one has the old folders.
import { useEffect, useState, type FC } from "react";
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { Preview, WindowContent, WindowFrame } from "@rouge-kit/components";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import type { EnvironmentSetup, SetupFailure } from "@rouge-kit/system/environments";
import { EnvironmentPage, type EnvironmentPageProps } from "./environmentPage.tsx";
import { useEnvironmentFolders } from "./useEnvironmentFolders.ts";
import { useEnvironmentLinks } from "./useEnvironmentLinks.ts";
import { useEnvironments, type EnvironmentStopRequest, type SettingsEnvironment } from "./useEnvironments.ts";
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
const HELD: EnvironmentSetup = { kind: "waiting", isMetered: true };

const environment = (id: string, name: string, color: SettingsEnvironment["color"], setup: EnvironmentSetup): SettingsEnvironment => ({
  id, name, color, setup, image: IMAGE, folders: ["/home/ada/files/Projects"], state: "stopped", sessions: [], ended: [],
  isRestartNeeded: false,
});

// Running, with a folder added since it started, two shells and an editor open.
const CHANGED: SettingsEnvironment = {
  ...environment("website", "Website", "green", { kind: "ready" }),
  folders: ["/home/ada/files/Projects", "/home/ada/files/Downloads"],
  state: "running",
  sessions: [
    { id: "one", name: "Shell", windows: 1, folder: "/home/ada/files/Projects" },
    { id: "two", name: "Server", windows: 0, folder: "/home/ada/files/Projects" },
  ],
  isRestartNeeded: true,
};
const OPEN_APPS = [{ ...APPS[0]!, isRunning: true, linked: ["website"] }, { ...APPS[1]!, linked: ["development"] }];

const LIST = [
  environment("development", "Development", "blue", RUNNING),
  environment("website", "Website", "green", NO_NETWORK),
  environment("tools", "Tools", "orange", HELD),
  environment("rust", "Rust", "purple", UNKNOWN_SIZE),
  environment("data", "Data", "teal", { kind: "ready" }),
];

// A download moves on a little each second, and a press of Retry or Download Anyway starts one.
// Stopping works, after two seconds or after as long as an entry asks for.
const sample = (
  start: readonly SettingsEnvironment[],
  apps: typeof APPS,
  startRequest: EnvironmentStopRequest | undefined,
  stopTime: number,
): readonly Fake[] => [
  fake(useEnvironments, function useSampleEnvironments() {
    const [environments, setEnvironments] = useState(start);
    const [stopRequest, setStopRequest] = useState(startRequest);
    useEffect(() => {
      if (stopRequest?.state !== "stopping") {
        return;
      }
      const timer = setTimeout(() => {
        const { environment: id } = stopRequest;
        setEnvironments(list => list.map(one => one.id === id
          ? { ...one, state: "stopped", sessions: [], isRestartNeeded: false } : one));
        setStopRequest({ environment: id, state: "stopped" });
      }, stopTime);
      return () => clearTimeout(timer);
    }, [stopRequest]);
    useEffect(() => {
      if (!environments.some(one => one.setup.kind === "fetching")) {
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
    }, [environments]);
    return {
      status: "ready", imagesStatus: "ready", environments,
      images: [{ id: "ubuntu", name: "Ubuntu 26.04", image: IMAGE, isDefault: true }],
      isSaving: stopRequest?.state === "stopping", problem: undefined, refusedFolder: undefined, stopRequest,
      stop: id => setStopRequest({ environment: id, state: "stopping" }),
      create: async () => undefined, rename: async () => false, setColor: () => {}, setFolders: () => {},
      refresh: () => {}, clearProblem: () => {},
      download: id => setEnvironments(list => list.map(one => one.id === id
        ? { ...one, setup: { kind: "fetching", received: 8_000_000, total: TOTAL } } : one)),
    };
  }),
  fake(useEnvironmentLinks, function useSampleLinks() {
    return {
      status: "ready", refusal: undefined, environments: start, apps, saving: undefined, problem: undefined,
      changeLink: () => {}, refresh: () => {},
    };
  }),
  fake(useProjectsFolder, function useSampleProjects() {
    return { isPending: false, path: "/home/ada/files/Projects" };
  }),
  fake(useEnvironmentFolders, function useSampleFolders() {
    return {
      home: "/home/ada", places: [{ kind: "projects", path: "/home/ada/files/Projects" }],
      canChoose: true, isChoosing: false, problem: undefined, choose: () => {},
    };
  }),
];

//
// Props.
//

interface SampleProps {
  readonly environments: readonly SettingsEnvironment[];
  readonly selected?: string;
  readonly apps?: typeof APPS;
  readonly stopRequest?: EnvironmentStopRequest;
  readonly isInitiallyAsking?: boolean;
  readonly stopTime?: number;
}

//
// Style.
//

// The app's own page in a window.

//
// Component.
//

const Sample: FC<SampleProps> = props => {
  const { environments, selected, apps = APPS, stopRequest, isInitiallyAsking, stopTime = 2000 } = props;
  return (
    <Preview>
      <Fakes fakes={sample(environments, apps, stopRequest, stopTime)}>
        <WindowFrame title="Settings" width={720} height={560}>
          <WindowContent>
            <EnvironmentPage environmentsService={ENVIRONMENTS} linksService={LINKS} defaultSelected={selected}
              isInitiallyAsking={isInitiallyAsking} />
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

const QuestionSample: FC = () => {
  const { runs } = useKnobs({ runs: knob("shellsAndApp", ["shellsAndApp", "backgroundOnly"]) });
  const isBackground = runs === "backgroundOnly";
  return <Sample key={runs} environments={[isBackground ? { ...CHANGED, sessions: [] } : CHANGED]} selected="website"
    apps={isBackground ? APPS : OPEN_APPS} isInitiallyAsking />;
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

export const FoldersWaiting = entry("Folder changes waiting", () => (
  <Sample environments={[CHANGED]} selected="website" apps={OPEN_APPS} />
), moving);

export const StopQuestion = entry("Question before stopping", () => <QuestionSample />, moving);

export const Stopping = entry("Stopping", () => (
  <Sample environments={[CHANGED]} selected="website" apps={OPEN_APPS}
    stopRequest={{ environment: "website", state: "stopping" }} stopTime={10_000} />
), moving);

export const Stopped = entry("Environment stopped", () => (
  <Sample environments={[{ ...CHANGED, state: "stopped", sessions: [], isRestartNeeded: false }]} selected="website"
    apps={OPEN_APPS} stopRequest={{ environment: "website", state: "stopped" }} />
), page);

export const StopFailed = entry("Stopping failed", () => (
  <Sample environments={[CHANGED]} selected="website" apps={OPEN_APPS}
    stopRequest={{ environment: "website", state: "failed" }} />
), moving);

export const ListWaiting = entry("List with folder changes waiting", () => (
  <Sample environments={[environment("development", "Development", "blue", { kind: "ready" }), CHANGED]}
    apps={OPEN_APPS} />
), moving);
