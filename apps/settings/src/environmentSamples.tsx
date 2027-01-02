// Made-up environments that behave, for the canvas alone (T3155): one state that the page's
// controllers share, so that a change is seen everywhere at once. Nothing is read, saved or started.
import { createContext, useContext, useEffect, useRef, useState, type FC, type ReactNode } from "react";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import {
  ENVIRONMENT_COLORS,
  type DevelopmentEnvironment,
  type EnvironmentColor,
  type EnvironmentSetup,
} from "@rouge-kit/system/environments";
import { useAccount } from "./useAccount.ts";
import { useEnvironmentFolders } from "./useEnvironmentFolders.ts";
import { useEnvironmentLinks } from "./useEnvironmentLinks.ts";
import { useEnvironments } from "./useEnvironments.ts";
import { useEnvironmentWork, type EnvironmentWork } from "./useEnvironmentWork.ts";
import { useProjectsFolder } from "./useProjectsFolder.ts";

//
// Types.
//

/** How each download of the sample goes, from the moment it is chosen. */
export type SampleDownloads = "work" | "fail" | "offline";

interface SampleEnvironment extends DevelopmentEnvironment {
  readonly work?: EnvironmentWork;
  /** The moments left of a phase that has no amounts. */
  readonly left?: number;
  /** From before homes were kept apart, and not started since. */
  readonly isOlder?: boolean;
}

interface Sample {
  readonly environments: readonly SampleEnvironment[];
  readonly linked: Readonly<Record<string, readonly string[]>>;
  readonly change: (id: string, change: Partial<SampleEnvironment>) => void;
  readonly add: (environment: SampleEnvironment) => void;
  readonly link: (app: string, environments: readonly string[]) => void;
  /** Opens a terminal in each that is ready, or ends all that runs. */
  readonly setRunning: (isRunning: boolean) => void;
}

//
// Constants.
//

const HOME = "/home/ada";
export const PROJECTS = `${HOME}/files/Projects`;
// What the folder picker gives, one after the other.
const PICKS = [PROJECTS, `${PROJECTS}/website`, `${HOME}/files/Downloads`, `${HOME}/files/Documents`];
export const IMAGES = [
  { id: "debian", name: "Debian 13", image: "example/debian:13", isDefault: true },
  { id: "ubuntu", name: "Ubuntu 26.04 LTS", image: "example/ubuntu:26.04", isDefault: false },
  { id: "fedora", name: "Fedora 45", image: "example/fedora:45", isDefault: false },
];
const APPS = [
  { id: "code", name: "Visual Studio Code", isRunning: true, hasRefused: false },
  { id: "zed", name: "Zed", isRunning: false, hasRefused: false },
];
const LINKED: Sample["linked"] = { code: ["development"], zed: [] };
const TOTAL = 388_000_000;
const STEP = 16_000_000;
const TICK_MS = 300;
// How many moments the new system takes to be built, and then to take the old one's place.
const BUILDING = 20;
const REPLACING = 8;

const environment = (
  id: string, name: string, color: EnvironmentColor, image: string, folders: readonly string[],
): SampleEnvironment => ({
  id, name, color, image, folders, state: "stopped", sessions: [], ended: [], setup: { kind: "ready" }, isRestartNeeded: false,
});

/** At work: a terminal is open in it, and the editor linked to it too. */
export const DEVELOPMENT: SampleEnvironment = {
  ...environment("development", "Development", "blue", "example/debian:13", [PROJECTS]),
  state: "running",
  sessions: [{ id: "one", name: "Shell", windows: 1, folder: PROJECTS }],
};
export const WEBSITE = environment("website", "Website", "green", "example/ubuntu:26.04", [`${PROJECTS}/website`, `${HOME}/files/Downloads`]);
export const EXPERIMENTS = environment("experiments", "Experiments", "orange", "example/fedora:45", []);
export const ENVIRONMENTS: readonly SampleEnvironment[] = [DEVELOPMENT, WEBSITE, EXPERIMENTS];
export const DOWNLOADING: EnvironmentSetup = { kind: "fetching", received: 96_000_000, total: TOTAL };

const STOPPED = { state: "stopped", sessions: [], isRestartNeeded: false } as const;

const SampleContext = createContext<Sample>(undefined as unknown as Sample);

const FAKES: readonly Fake[] = [
  fake(useAccount, function useSampleAccount() {
    return { isAdministrator: true, hasDevMode: true, isChecking: false, onRetry: () => {} };
  }),
  fake(useProjectsFolder, function useSampleProjects() {
    return { isPending: false, path: PROJECTS };
  }),
  fake(useEnvironmentFolders, function useSampleFolders(paths, isDisabled, onChange) {
    const next = PICKS.find(path => !paths.includes(path));
    return {
      home: HOME,
      places: [
        { kind: "projects", path: PROJECTS },
        { kind: "downloads", path: `${HOME}/files/Downloads` },
        { kind: "documents", path: `${HOME}/files/Documents` },
      ],
      canChoose: !isDisabled && next !== undefined,
      isChoosing: false,
      problem: undefined,
      choose: () => next && onChange([...paths, next]),
    };
  }),
  fake(useEnvironments, function useSampleEnvironments() {
    const { environments, change, add } = useContext(SampleContext);
    const made = useRef(0);
    return {
      status: "ready", imagesStatus: "ready", environments, images: IMAGES, pastImages: [],
      isSaving: false, problem: undefined, refusedFolder: undefined,
      restartNeeded: environments.filter(one => one.isRestartNeeded).map(one => one.id),
      create: async (name, image, folders) => {
        const id = `new-${++made.current}`;
        const color = ENVIRONMENT_COLORS.find(word => !environments.some(one => one.color === word)) ?? "blue";
        const full = IMAGES.find(one => one.id === image)!.image;
        add({ ...environment(id, name, color, full, folders), setup: { kind: "fetching" } });
        return id;
      },
      rename: async ({ id }, name) => {
        change(id, { name });
        return true;
      },
      setColor: ({ id }, color) => change(id, { color }),
      // What runs keeps the folders it started with.
      setFolders: ({ id, state }, folders) => change(id, { folders, isRestartNeeded: state === "running" }),
      refresh: () => {}, clearProblem: () => {},
    };
  }),
  fake(useEnvironmentWork, function useSampleWork() {
    const { environments, change } = useContext(SampleContext);
    const find = (id: string) => environments.find(one => one.id === id);
    return {
      workOf: id => find(id)?.work,
      canRebuild: id => !find(id)?.isOlder,
      download: id => change(id, { setup: { kind: "fetching" } }),
      restart: id => change(id, { work: { kind: "restarting" } }),
      rebuild: id => change(id, { work: { kind: "rebuilding", phase: "downloading" } }),
      cancelRebuild: id => change(id, { work: undefined, left: undefined }),
      remove: id => change(id, { work: { kind: "removing" } }),
    };
  }),
  fake(useEnvironmentLinks, function useSampleLinks() {
    const { environments, linked, link } = useContext(SampleContext);
    return {
      status: "ready", refusal: undefined, environments, saving: undefined, problem: undefined, refresh: () => {},
      apps: APPS.map(app => ({ ...app, linked: linked[app.id] ?? [] })),
      changeLink: (app, id, shouldLink) => {
        const others = (linked[app] ?? []).filter(one => one !== id);
        link(app, shouldLink ? [...others, id] : others);
      },
    };
  }),
];

//
// Props.
//

interface EnvironmentSamplesProps {
  readonly environments: readonly SampleEnvironment[];
  /** Nothing goes on by itself: for a picture. */
  readonly isStill?: boolean;
  readonly downloads?: SampleDownloads;
  readonly children: ReactNode;
}

//
// Component.
//

/** What one moment does to an environment that is at something. */
function moved(one: SampleEnvironment, downloads: SampleDownloads): SampleEnvironment {
  const { work, setup } = one;
  const stopped = { ...one, ...STOPPED };
  if (work?.kind === "restarting") {
    return { ...stopped, work: undefined };
  }
  const isRebuilding = work?.kind === "rebuilding";
  if (isRebuilding && work.phase !== "downloading") {
    const left = (one.left ?? 0) - 1;
    if (downloads === "fail") {
      return { ...one, left: undefined, work: { kind: "rebuildFailed", reason: "failed" } };
    }
    if (left > 0) {
      return { ...one, left };
    }
    // What runs is ended now, and not before.
    return work.phase === "building"
      ? { ...stopped, left: REPLACING, work: { kind: "rebuilding", phase: "replacing" } }
      : { ...one, left: undefined, work: undefined };
  }
  const at = isRebuilding ? work : setup.kind === "fetching" ? setup : undefined;
  if (!at) {
    return one;
  }
  const received = (at.received ?? 0) + STEP;
  if (downloads === "fail" && received > 4 * STEP) {
    return isRebuilding
      ? { ...one, work: { kind: "rebuildFailed", reason: "diskFull" } }
      : { ...one, setup: { kind: "failed", reason: "diskFull" } };
  }
  if (received >= TOTAL) {
    return isRebuilding
      ? { ...one, left: BUILDING, work: { kind: "rebuilding", phase: "building" } }
      : { ...one, setup: { kind: "ready" } };
  }
  const far = downloads === "offline"
    ? { received: at.received, total: at.total, isWaitingForNetwork: true as const }
    : { received, total: TOTAL };
  return isRebuilding ? { ...one, work: { kind: "rebuilding", phase: "downloading", ...far } } : { ...one, setup: { kind: "fetching", ...far } };
}

/** For a control of the canvas: whether something runs in an environment of the sample. */
export function useSampleTerminals() {
  const { environments, setRunning } = useContext(SampleContext);
  return { isRunning: environments.some(one => one.state === "running"), setRunning };
}

export const EnvironmentSamples: FC<EnvironmentSamplesProps> = props => {
  const { environments: start, isStill, downloads = "work", children } = props;
  const [begun, setBegun] = useState(start);
  const [environments, setEnvironments] = useState(start);
  const [linked, setLinked] = useState(LINKED);
  // Another start: everything is as it says again.
  if (begun !== start) {
    setBegun(start);
    setEnvironments(start);
    setLinked(LINKED);
  }
  const isAtWork = environments.some(({ work, setup }) => setup.kind === "fetching" || work?.kind === "rebuilding");

  useEffect(() => {
    if (isStill || !isAtWork) {
      return;
    }
    const timer = setInterval(() => setEnvironments(list => list.map(one =>
      one.work?.kind === "restarting" ? one : moved(one, downloads))), TICK_MS);
    return () => clearInterval(timer);
  }, [isStill, isAtWork, downloads]);

  const change = (id: string, next: Partial<SampleEnvironment>) => {
    setEnvironments(list => list.map(one => one.id === id ? { ...one, ...next } : one));
    if (next.work?.kind === "restarting") {
      setTimeout(() => setEnvironments(list => list.map(one =>
        one.id === id && one.work?.kind === "restarting" ? moved(one, downloads) : one)), 1500);
    } else if (next.work?.kind === "removing") {
      setTimeout(() => setEnvironments(list => list.filter(one => one.id !== id || one.work?.kind !== "removing")), 1500);
    }
  };

  return (
    <SampleContext.Provider value={{
      environments, linked, change,
      add: one => setEnvironments(list => [...list, one]),
      link: (app, ids) => setLinked(now => ({ ...now, [app]: ids })),
      setRunning: isRunning => setEnvironments(list => list.map(one =>
        !isRunning ? { ...one, ...STOPPED }
          : one.setup.kind !== "ready" ? one
            : { ...one, state: "running", sessions: [{ id: "one", name: "Shell", windows: 1 }] })),
    }}>
      <Fakes fakes={FAKES}>{children}</Fakes>
    </SampleContext.Provider>
  );
};
