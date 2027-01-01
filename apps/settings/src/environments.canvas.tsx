// T3041. Environments over sample data: what Settings says when one is removed.
import { useState, type FC } from "react";
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { Preview, WindowContent, WindowFrame } from "@rouge-kit/components";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import type { DevelopmentEnvironment } from "@rouge-kit/system/environments";
import { EnvironmentPage, type EnvironmentPageProps } from "./environmentPage.tsx";
import { useEnvironmentFolders } from "./useEnvironmentFolders.ts";
import { useEnvironmentLinks } from "./useEnvironmentLinks.ts";
import { useEnvironments, type EnvironmentRemoveRequest } from "./useEnvironments.ts";
import { useProjectsFolder } from "./useProjectsFolder.ts";

//
// Constants.
//

const IMAGE = "example/ubuntu:26.04";
// The fakes below never call a service.
const ENVIRONMENTS = {} as EnvironmentPageProps["environmentsService"];
const LINKS = {} as EnvironmentPageProps["linksService"];
const APPS = [
  { id: "code", name: "Visual Studio Code", isRunning: false, linked: ["development", "website"], hasRefused: false },
  { id: "zed", name: "Zed", isRunning: false, linked: ["development"], hasRefused: false },
];
const environment = (id: string, name: string, color: DevelopmentEnvironment["color"]): DevelopmentEnvironment => ({
  id, name, color, setup: { kind: "ready" }, image: IMAGE, folders: ["/home/ada/files/Projects"], state: "stopped", sessions: [], ended: [],
});

// Running, with two shells and an editor open.
const CHANGED: DevelopmentEnvironment = {
  ...environment("website", "Website", "green"),
  folders: ["/home/ada/files/Projects", "/home/ada/files/Downloads"],
  state: "running",
  sessions: [
    { id: "one", name: "Shell", windows: 1, folder: "/home/ada/files/Projects" },
    { id: "two", name: "Server", windows: 0, folder: "/home/ada/files/Projects" },
  ],
};
const OPEN_APPS = [{ ...APPS[0]!, isRunning: true, linked: ["website"] }, { ...APPS[1]!, linked: ["development"] }];

// Removing takes two seconds and works.
const sample = (
  start: readonly DevelopmentEnvironment[],
  apps: typeof APPS,
  startRemoval: EnvironmentRemoveRequest | undefined,
): readonly Fake[] => [
  fake(useEnvironments, function useSampleEnvironments() {
    const [environments, setEnvironments] = useState(start);
    const [removeRequest, setRemoveRequest] = useState(startRemoval);
    return {
      status: "ready", imagesStatus: "ready", environments,
      images: [{ id: "ubuntu", name: "Ubuntu 26.04", image: IMAGE, isDefault: true }],
      isSaving: removeRequest?.state === "removing", removeRequest, problem: undefined, refusedFolder: undefined,
      restartNeeded: [],
      // Removing takes two seconds and works.
      remove: async id => {
        setRemoveRequest({ environment: id, state: "removing" });
        await new Promise(done => setTimeout(done, 2000));
        setEnvironments(list => list.filter(one => one.id !== id));
        setRemoveRequest({ environment: id, state: "removed" });
        return true;
      },
      create: async () => undefined, rename: async () => false, setColor: () => {}, setFolders: () => {},
      refresh: () => {}, clearProblem: () => {},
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
  readonly environments: readonly DevelopmentEnvironment[];
  readonly selected?: string;
  readonly apps?: typeof APPS;
  readonly removeRequest?: EnvironmentRemoveRequest;
  readonly isInitiallyAskingRemoval?: boolean;
  /** Of the window, to see a whole page. */
  readonly height?: number;
}

//
// Style.
//

// The app's own page in a window.

//
// Component.
//

const Sample: FC<SampleProps> = props => {
  const { environments, selected, apps = APPS } = props;
  const { removeRequest, isInitiallyAskingRemoval, height = 560 } = props;
  return (
    <Preview>
      <Fakes fakes={sample(environments, apps, removeRequest)}>
        <WindowFrame title="Settings" width={720} height={height}>
          <WindowContent>
            <EnvironmentPage environmentsService={ENVIRONMENTS} linksService={LINKS} defaultSelected={selected}
              isInitiallyAskingRemoval={isInitiallyAskingRemoval} />
          </WindowContent>
        </WindowFrame>
      </Fakes>
    </Preview>
  );
};

const IDLE = environment("website", "Website", "green");
const DEVELOPMENT = environment("development", "Development", "blue");
// An editor linked to it and open, and a shell in a terminal.
const IN_USE: DevelopmentEnvironment = {
  ...CHANGED, sessions: CHANGED.sessions.slice(0, 1),
};
const EDITOR = [{ ...APPS[0]!, isRunning: true, linked: ["website", "development"] }];

const FailedRemovalSample: FC = () => {
  const { answer } = useKnobs({ answer: knob<"failed" | "unconfirmed">("failed", ["failed", "unconfirmed"]) });
  return <Sample key={answer} environments={[IDLE]} selected="website" apps={[]} height={TALL}
    removeRequest={{ environment: "website", state: answer }} />;
};

//
// Entries.
//

const page = { group: "Apps/Settings", size: [768, 608], padding: 24, background: "sunken" } as const;
const moving = { ...page, moving: true } as const;
// A window that holds an environment's whole page.
const TALL = 760;
const tall = { ...moving, size: [768, 808] } as const;

export const RemoveOnPage = entry("Remove and Stop on one page", () => (
  <Sample environments={[DEVELOPMENT, CHANGED]} selected="website" apps={OPEN_APPS} height={880} />
), { ...moving, size: [768, 928] });

export const RemoveIdle = entry("Removing an idle environment", () => (
  <Sample environments={[DEVELOPMENT, IDLE]} selected="website" apps={[]} height={TALL} isInitiallyAskingRemoval />
), tall);

export const RemoveInUse = entry("Removing one in use", () => (
  <Sample environments={[DEVELOPMENT, IN_USE]} selected="website" apps={EDITOR} height={TALL}
    isInitiallyAskingRemoval />
), tall);

export const RemoveLast = entry("Removing the last environment", () => (
  <Sample environments={[DEVELOPMENT]} selected="development" apps={[]} height={TALL} isInitiallyAskingRemoval />
), tall);

export const RemoveFails = entry("Removal fails", () => <FailedRemovalSample />, tall);

export const NoneLeft = entry("No environments left", () => <Sample environments={[]} apps={[]} />, moving);
