// A stand-in for a service of the system's, for tests (@rouge-kit/system/testing; T817): it listens
// on a socket of its own in a temporary folder and answers each call as the test says, whole or cut
// anywhere. A canvas entry needs none of it: it fakes the controller (D209).
import { existsSync, mkdirSync, readFileSync, renameSync, rmSync, writeFileSync } from "node:fs";
import { mkdir, mkdtemp, readFile, rename, rm, writeFile } from "node:fs/promises";
import { createServer, type Socket } from "node:net";
import { tmpdir } from "node:os";
import { dirname, join } from "node:path";
import { fileURLToPath } from "node:url";
import { isDeepStrictEqual } from "node:util";
import type { RecoveryKey as RecoveryKeyHandle } from "@rouge-kit/react";
import { RecoveryKey } from "@rouge-kit/react/recovery-key";
import { listAt, type Accounts } from "./accountsList.ts";
import { accountsServiceOver, type AccountsService } from "./accountsService.ts";
import { privacyAfter } from "./privacyTesting.ts";
import { networkAt, type Network } from "./network.ts";
import {
  ENVIRONMENT_COLORS, ENVIRONMENTS_SOCKET, environmentsAt, type AppLink, type DevelopmentEnvironment, type DevelopmentEnvironments, type DevelopmentEnvironmentsService,
  type Environment, type EnvironmentChange, type EnvironmentImage, type EnvironmentImagesRead, type PastEnvironmentImage, type EnvironmentLinks, type EnvironmentLinksService, type Environments, type EnvironmentSetup, type EnvironmentsRead, type LinkableAppsRead,
  type LinkChange, type LinksRead, type SessionStart, type SetupFailure,
} from "./environments.ts";
import { disksAt, type Disks, type DisksPlaces } from "./disks.ts";
import { answersAt, type Answers, type AnswerState, type AnswersRead, type AnswersSave, type AnswersService } from "./answersService.ts";
import { bluetoothAt, type Bluetooth } from "./bluetooth.ts";
import { fakeBluetoothService, type FakeBluetoothControls, type FakeBluetoothStart } from "./bluetoothTesting.ts";
import { PERMISSIONS_SOCKET, permissionQuestionsAt, type PermissionQuestions } from "./permissionQuestions.ts";
import { deviceUsesAt, type DeviceUse } from "./deviceUses.ts";
import { powerService } from "./powerService.ts";
import { observeRunningApps as observe, type RunningApp } from "./runningApps.ts";
import type { ServiceAddress, ServiceMethod } from "./serviceCall.ts";
import type { ChooseFolderOptions, ChooseFolderResult, FolderChooser } from "./folderChooser.ts";
import type { BatteryHistory, ChargeLimit } from "./batteryValues.ts";
import { sleepRecord, type SleepRecord } from "./sleepHistory.ts";
import type { AppearanceSettings, Battery, SystemValue, ComputerKeyboard, ComputerName, OwnSource, Remembered, SoundDevices, TimeZoneList, WallpaperSettings } from "./sources.ts";

export { testClock, type TestClock } from "./testClock.ts";

export { FAKE_CITY_LIST, fakeCities, startFakeCities } from "./citiesTesting.ts";
export type { FakeCities, FakeCitiesOptions } from "./citiesTesting.ts";

/** Use the reader of `apps.running` on a test's own `app.slice` folder. It waits `interval`
 *  milliseconds between readings. Call the returned function to stop it. */
export function observeRunningApps(
  onValue: (value: readonly RunningApp[]) => void,
  onNoService: () => void,
  { folder, interval }: { readonly folder: string; readonly interval: number },
): () => void {
  // A missing option in a JavaScript test must never select the reader's session defaults.
  if (typeof folder !== "string" || !folder) throw new TypeError("Expected an app.slice folder");
  if (!Number.isInteger(interval) || interval < 1) throw new TypeError("Expected a positive interval in milliseconds");
  return observe(onValue, onNoService, folder, interval);
}

export interface FakeCall {
  /** The method, without the interface's name. */
  readonly method: string;
  readonly parameters: Record<string, unknown>;
  /** The caller takes several answers. */
  readonly isFollowed: boolean;
  /** Resolves when the caller has gone. */
  readonly left: Promise<void>;
  /** One answer before the last. */
  readonly progress: (parameters: object) => void;
  /** The last answer. */
  readonly answer: (parameters: object) => void;
  /** An error of the service's, by its name without the interface's. */
  readonly fail: (error: string, parameters?: object) => void;
  /** Bytes as they are: half an answer, two at once, or none. */
  readonly write: (bytes: string | Uint8Array) => void;
  readonly close: () => void;
}

export interface FakeService {
  /** The runtime folder that a person's service is in: XDG_RUNTIME_DIR for an app under test. */
  readonly folder: string;
  /** The calls that came, by method, in order. */
  readonly calls: readonly string[];
  /** `method`, asked of this fake. */
  readonly at: <P extends object, R>(method: ServiceMethod<P, R>) => ServiceMethod<P, R>;
  readonly stop: () => Promise<void>;
}

/** Starts a fake of `service`; `onCall` answers each call to its interface. In a new folder, which
 *  goes as it stops, or in `givenFolder`, which stays, so that a service can start again there. */
export async function startFakeService(service: ServiceAddress, onCall: (call: FakeCall) => void, givenFolder?: string): Promise<FakeService> {
  const folder = givenFolder ?? await mkdtemp(join(tmpdir(), "kit-"));
  const path = join(folder, "perPerson" in service.socket ? service.socket.perPerson : "service");
  await mkdir(dirname(path), { recursive: true });
  const calls: string[] = [];
  const open = new Set<Socket>();
  const server = createServer((socket) => {
    open.add(socket);
    const left = new Promise<void>((resolve) => socket.on("close", () => {
      open.delete(socket);
      resolve();
    }));
    socket.on("error", () => {});
    const send = (message: object) => socket.write(JSON.stringify(message) + "\0");
    let text = "";
    socket.setEncoding("utf8");
    socket.on("data", (data: string) => {
      text += data;
      const end = text.indexOf("\0");
      if (end < 0) return;
      const call = JSON.parse(text.slice(0, end)) as { method: string; parameters?: Record<string, unknown>; more?: boolean };
      text = "";
      if (!call.method.startsWith(`${service.interface}.`)) return send({ error: "org.varlink.service.MethodNotFound", parameters: {} });
      const method = call.method.slice(service.interface.length + 1);
      calls.push(method);
      onCall({
        method, parameters: call.parameters ?? {}, isFollowed: call.more === true, left,
        progress: (parameters) => send({ parameters, continues: true }),
        answer: (parameters) => send({ parameters }),
        fail: (error, parameters = {}) => send({ error: `${service.interface}.${error}`, parameters }),
        write: (bytes) => socket.write(bytes),
        close: () => socket.end(),
      });
    });
  });
  await new Promise<void>((resolve, reject) => {
    server.once("error", reject);
    server.listen(path, resolve);
  });
  return {
    folder, calls,
    at: (method) => ({ ...method, service: { ...method.service, socket: { path } } }),
    stop: async () => {
      for (const socket of open) socket.destroy();
      await new Promise((resolve) => server.close(resolve));
      if (givenFolder === undefined) await rm(folder, { recursive: true, force: true });
    },
  };
}

export interface FakePowerState {
  /** Whether the computer can set its brightness by itself; `null` while the service does not know. */
  readonly isCapable: boolean | null;
  readonly isOn: boolean;
  /** False: a change is refused, as when it cannot be saved. */
  readonly canSave: boolean;
}

export interface FakePower {
  /** XDG_RUNTIME_DIR for an app under test. */
  readonly folder: string;
  /** How many follow its state now. */
  readonly followers: () => number;
  /** A change made elsewhere. It is told, also when nothing of it is new. */
  readonly set: (state: Partial<FakePowerState>) => void;
  /** The service ends, and its socket with it. */
  readonly end: () => Promise<void>;
  /** It is there again, as it was. */
  readonly start: () => Promise<void>;
  /** Ends it for good, and removes its folder. */
  readonly stop: () => Promise<void>;
}

/** A stand-in for the power service (`brightness`), with automatic brightness possible and on unless
 *  `state` says otherwise. As the real one does, it answers a change before it tells of it. */
export async function startFakePower(state: Partial<FakePowerState> = {}): Promise<FakePower> {
  const folder = await mkdtemp(join(tmpdir(), "kit-"));
  let now: FakePowerState = { isCapable: true, isOn: true, canSave: true, ...state };
  let service: FakeService | undefined;
  const followers = new Set<FakeCall>();

  const snapshot = () => {
    const light = { available: true, auto_capable: now.isCapable === true, auto_enabled: now.isOn, effective_bps: 6000, manual_bps: 6000, dimmed: false, sensor_state: "ok" };
    return {
      display: light, keyboard: light,
      prefs: { auto_brightness: now.isOn, keyboard_idle_timeout_sec: 30 },
      auto_brightness_capable: now.isCapable,
    };
  };
  const set = (changed: Partial<FakePowerState>) => {
    now = { ...now, ...changed };
    for (const follower of followers) follower.progress(snapshot());
  };

  const onCall = (call: FakeCall) => {
    if (call.method === "Subscribe" && call.isFollowed) {
      followers.add(call);
      void call.left.then(() => followers.delete(call));
      return call.progress(snapshot());
    }
    const { auto_brightness: isOn, ...others } = call.parameters;
    if (call.method !== "SetPreferences" || typeof isOn !== "boolean" || Object.keys(others).length > 0) return call.fail("InvalidParameter");
    if (!now.canSave) return call.fail("Failed");
    call.answer({ prefs: { ...snapshot().prefs, auto_brightness: isOn } });
    setTimeout(() => set({ isOn }), 30);
  };

  const start = async () => {
    service = await startFakeService(powerService, onCall, folder);
  };
  const end = async () => {
    await service?.stop();
    service = undefined;
  };
  await start();
  return {
    folder, set, start, end,
    followers: () => followers.size,
    stop: async () => {
      await end();
      await rm(folder, { recursive: true, force: true });
    },
  };
}

/** What the apps service answers while the apps that come with the system cannot be read (T1159), by
 *  method, for `call.answer(unreadableImage.List)`: one app in the account, whose source has another
 *  build, and an app of that source that is not in the account. `appsService` reads the first as an
 *  app of which it is not known whether the system has a copy or whether there is an update, and the
 *  second as one that may not be offered for an install. */
export const unreadableImage = {
  List: {
    apps: [{
      id: "org.gnome.Maps", name: "Maps", version: "49.2", source: "flathub", commit: "5c1f", disk: 12582912,
      place: "account", in_image: false, running: false, update_missing: "not-known",
    }],
    image_apps: "not-known",
    shared_disk: 2469606195,
    sources: [{ name: "flathub", title: "Flathub", ours: false, state: "on", branch: "stable", catalogue_missing: "never-fetched", mark: "a07b" }],
    open_mark: "5e1f",
    sources_mark: "5e88",
  },
  Look: {
    id: "org.gnome.Calculator", source: "flathub", branch: "stable", name: "Calculator", developer: "The GNOME Project", version: "49.1",
    commit: "9e02", download: 3145728, disk: 12582912, brings: [], can_missing: "not-known", permissions_missing: "not-given",
  },
} as const;

export interface FakeAnswers {
  /** `answersService`, asked of this stand-in. */
  readonly service: AnswersService;
  /** `answers`, of this stand-in. */
  readonly answers: Answers;
  /** Its socket. */
  readonly path: string;
  /** Where it writes the person's revision, as the service does. */
  readonly folder: string;
  /** The service started again: the revision's file is gone until the next call. */
  readonly restart: () => void;
  /** The calls that came, by method, in order. */
  readonly calls: readonly string[];
  /** What `rouge-apps` does when an app is removed (`Forget`): its answers are gone, and the revision is
   *  higher. */
  readonly forget: (app: string) => void;
  readonly stop: () => Promise<void>;
}

/** A stand-in for the answers service, which keeps `answers` (an app's id to what was said about its
 *  notifications) from revision 41, and refuses a save for an older one. It keeps `microphone` and
 *  `reauthentication` too, once saved, and `reached`, which it says of every app, `unanswered` until
 *  saved. With `folders` (an app's id to what was said of `files` and of each folder's word, `{}` for
 *  none) it knows those words too. A test that wants another end of a call takes it in `onCall`,
 *  and calls `serve` for the usual one. */
export async function startFakeAnswers(
  answers: Readonly<Record<string, boolean>> = {},
  onCall: (call: FakeCall, serve: () => void) => void = (_, serve) => serve(),
  folders?: Readonly<Record<string, Readonly<Record<string, boolean>>>>,
): Promise<FakeAnswers> {
  const kept = new Map(Object.entries(answers));
  /** What was said about each other word, by app. */
  const others = { microphone: new Map<string, boolean>(), reauthentication: new Map<string, boolean>(), reached: new Map<string, boolean>() };
  const isOther = (word: string): word is keyof typeof others => Object.hasOwn(others, word);
  /** With `folders`, a service that knows the words of folders: by app, `files` and each of theirs. */
  const ofFolders = new Map(Object.entries(folders ?? {}).map(([app, said]) => [app, new Map(Object.entries(said))]));
  const isFolders = (word: string) => folders !== undefined && (word === "files" || /^folder:r[ow]:./.test(word));
  let revision = 41;
  const appOf = (id: string) => {
    const yes = kept.get(id);
    const state: AnswerState = yes === undefined ? "unanswered" : yes ? "yes" : "no";
    const more = Object.entries(others).flatMap(([word, said]) => said.has(id)
      ? [{ word, state: said.get(id) ? "yes" : "no", may_ask: false }]
      : word === "reached" ? [{ word, state: "unanswered", may_ask: true }] : []);
    const said = ofFolders.get(id);
    const more2 = folders === undefined ? [] : [...new Set(["files", ...(said?.keys() ?? [])])].map((word) => {
      const isYes = said?.get(word);
      return { word, state: isYes === undefined ? "unanswered" : isYes ? "yes" : "no", may_ask: isYes === undefined };
    });
    return { id, words: [{ word: "notifications", state, may_ask: yes === undefined }, ...more, ...more2] };
  };
  let folder = "";
  const file = () => join(folder, `${process.getuid!()}.json`);
  /** As the service writes it: before the reply, whole, and only when it says something new. */
  const say = () => {
    const text = `{"version":1,"revision":${revision}}\n`;
    if (existsSync(file()) && readFileSync(file(), "utf8") === text) return;
    writeFileSync(`${file()}.new`, text);
    renameSync(`${file()}.new`, file());
  };
  const forget = (app: string) => {
    kept.delete(app);
    for (const said of Object.values(others)) said.delete(app);
    ofFolders.delete(app);
    revision++;
    say();
  };
  const serve = (call: FakeCall) => {
    const { app, origin, answers: given, revision: known } = call.parameters as { app?: string; origin?: string; answers?: { word: string; yes: boolean }[]; revision?: number };
    if (call.method === "Read") {
      say();
      return call.answer({ apps: (app === undefined ? [...new Set([kept, ofFolders, ...Object.values(others)].flatMap((said) => [...said.keys()]))].sort() : [app]).map(appOf), revision });
    }
    if (call.method === "Forget" && app !== undefined) {
      forget(app);
      return call.answer({});
    }
    if (call.method !== "Save" || app === undefined || given === undefined || (origin === "settings" && known === undefined)) return call.fail("BadRequest");
    if (known !== undefined && known !== revision) return call.fail("Changed");
    if (given.some(({ word }) => word !== "notifications" && !isOther(word) && !isFolders(word))) return call.fail("UnknownWord");
    for (const { word, yes } of given) {
      if (!isFolders(word)) (isOther(word) ? others[word] : kept).set(app, yes);
      else ofFolders.set(app, (ofFolders.get(app) ?? new Map()).set(word, yes));
    }
    revision++;
    say();
    call.answer({ app: appOf(app), revision });
  };
  const fake = await startFakeService({ interface: "com.rougeos.Answers", socket: { path: "" } }, (call) => onCall(call, () => serve(call)));
  const path = join(fake.folder, "service");
  folder = join(fake.folder, "answers");
  mkdirSync(folder);
  const { service, ...followed } = answersAt(path, folder);
  return {
    path, folder, service, answers: followed, calls: fake.calls, forget, stop: fake.stop,
    restart: () => rmSync(file(), { force: true }),
  };
}

/** What `answersService` answers, for the fake controller of a canvas entry: a list, a save refused
 *  because something changed meanwhile, a save that is not known, and a system without the service. */
export const fakeAnswers: {
  readonly list: AnswersRead;
  readonly changed: AnswersSave;
  readonly notKnown: AnswersSave;
  readonly noService: AnswersRead;
} = {
  list: {
    kind: "read", revision: 41,
    apps: [
      { id: "org.gnome.Calendar", words: [{ word: "notifications", state: "yes", mayAsk: false }] },
      { id: "org.gnome.Maps", words: [{ word: "notifications", state: "no", mayAsk: false }] },
    ],
  },
  changed: { kind: "refused", reason: "changed" },
  notKnown: { kind: "notKnown" },
  noService: { kind: "noService" },
};

/** What `sound.devices` holds, for the fake controller of a canvas entry: speakers and a microphone
 *  in use, and a screen and a line input with nothing connected. */
export const fakeSoundDevices: Required<SoundDevices> = {
  outputs: [{ id: 1, name: "Speakers", kind: "speakers", number: undefined, isDefault: true }],
  inputs: [{ id: 2, name: "Microphone", kind: "microphone", number: undefined, isDefault: true }],
  disconnectedOutputs: [{ id: 3, name: "Screen", kind: "screen", number: undefined, isDefault: false }],
  disconnectedInputs: [{ id: 4, name: "Line In", kind: "line-in", number: undefined, isDefault: false }],
};

/** An environment of the stand-in: what is left out is stopped, empty and ready, of the default image and
 *  of a color that no other has. */
export interface FakeEnvironment extends Environment {
  readonly folders?: DevelopmentEnvironment["folders"];
  readonly state?: DevelopmentEnvironment["state"];
  readonly sessions?: DevelopmentEnvironment["sessions"];
  readonly ended?: DevelopmentEnvironment["ended"];
  readonly image?: string;
  readonly setup?: EnvironmentSetup;
}

export interface FakeEnvironmentsStart {
  readonly environments?: readonly FakeEnvironment[];
  /** An app's id to the environments' ids, in the order linked; an empty list is a "Don't Link". */
  readonly links?: Readonly<Record<string, readonly string[]>>;
  /** The apps that wait for an answer. */
  readonly requests?: readonly string[];
  /** Paths that `create` and `setFolders` refuse as no folder of an environment. */
  readonly refusedFolders?: readonly string[];
  /** What `images` says; two of them where left out. */
  readonly images?: readonly EnvironmentImage[];
  /** The images that are no longer offered; where left out, the answer has no list of them, as before
   *  image 44. */
  readonly pastImages?: readonly PastEnvironmentImage[];
  /** What `linkableApps` says; none where left out. */
  readonly linkableApps?: readonly string[];
  /** Whether the person has Developer Mode on; not told where left out. */
  readonly isDeveloperModeOn?: boolean;
  /** A service from before image 37: no images, no apps, no colors, no `Watch`. `set` does not change
   *  it. */
  readonly isOlder?: boolean;
}

export interface FakeEnvironments {
  /** XDG_RUNTIME_DIR for an app under test, the socket in it, and the service's `requests` file. */
  readonly folder: string;
  readonly path: string;
  readonly file: string;
  /** The `links`, `linksService`, `environments`, `developmentEnvironments` and
   *  `developmentEnvironmentsService` of the stand-in. */
  readonly links: EnvironmentLinks;
  readonly linksService: EnvironmentLinksService;
  readonly environments: Environments;
  readonly developmentEnvironments: DevelopmentEnvironments;
  readonly developmentEnvironmentsService: DevelopmentEnvironmentsService;
  /** The methods that came, in order. */
  readonly calls: readonly string[];
  /** A change made from elsewhere: what is left out stays. */
  readonly set: (changes: FakeEnvironmentsStart) => void;
  /** Where an environment's download is now. As the service, it replaces the `requests` file when the
   *  state or the reason is another, and not for the bytes alone. */
  readonly setSetup: (environment: string, setup: EnvironmentSetup) => void;
  readonly stop: () => Promise<void>;
}

/** About what the image is. */
const FAKE_IMAGE_BYTES = 400_000_000;
const WIRE_FAILURES: Readonly<Record<SetupFailure, string>> = {
  noNetwork: "no_network", diskFull: "disk_full", notFound: "not_found", broken: "broken", failed: "failed",
};
const FAKE_IMAGES: readonly EnvironmentImage[] = [
  { id: "standard", name: "Linux 1", image: "registry.example/development:1", isDefault: true },
  { id: "other", name: "Linux 2", image: "registry.example/other:2", isDefault: false },
];
const WIRE_CAUSES = { networkRestarted: "network_restarted", stoppedByPerson: "stopped_by_person", engineFailed: "engine_failed", other: "other" } as const;

/** A stand-in for the environments service: it keeps the environments, their sessions, the links and
 *  the requests, and at each change replaces the `requests` file and answers those that called
 *  `Watch`, as the service does (`isOlder`: it has no `Watch`). A new session
 *  where the image is not ready starts the download (`fetching`, from 0 bytes) and is refused
 *  "preparing"; the test moves it on with `setSetup`. It asks nothing of dev mode or of the caller: a
 *  test that wants another end of a call takes it in `onCall` (`call.fail("Refused", { reason:
 *  "not_in_dev_mode" })`, `call.close()`), and calls `serve` for the usual one. */
export async function startFakeEnvironments(
  start: FakeEnvironmentsStart = {},
  onCall: (call: FakeCall, serve: () => void) => void = (_, serve) => serve(),
): Promise<FakeEnvironments> {
  let images = start.images ?? FAKE_IMAGES;
  let linkableApps = start.linkableApps ?? [];
  let { isDeveloperModeOn } = start;
  const defaultImage = () => images.find((one) => one.isDefault)?.image;
  /** As the service: one that no other has, while one is left. */
  const freeColor = (others: readonly Environment[]) =>
    ENVIRONMENT_COLORS.find((color) => others.every((one) => one.color !== color)) ?? ENVIRONMENT_COLORS[others.length % ENVIRONMENT_COLORS.length];
  const completed = (added: readonly FakeEnvironment[], to: readonly DevelopmentEnvironment[] = []) => added.reduce<readonly DevelopmentEnvironment[]>(
    (done, { id, name, color = freeColor([...done, ...added]), folders = [], state = "stopped", sessions = [], ended = [], image = defaultImage(), setup = { kind: "ready" } }) =>
      [...done, { id, name, color, folders, state, sessions, ended, image, setup }],
    to,
  );
  let environments = completed(start.environments ?? []);
  const links = new Map(Object.entries(start.links ?? {}).map(([app, ids]) => [app, { ids: [...ids], isRefused: ids.length === 0 }]));
  let requests = [...(start.requests ?? [])];
  let refusedFolders = start.refusedFolders ?? [];
  let written = 0;
  let made = 0;
  let file = "";
  /** Those that called `Watch` and are still there. */
  const watchers = new Set<FakeCall>();
  let changes = 0;
  const told = () => {
    changes++;
    for (const watcher of watchers) watcher.progress({ change: changes });
  };
  const changed = () => {
    told();
    writeFileSync(`${file}.new`, String(++written));
    renameSync(`${file}.new`, file);
  };
  const found = (id: unknown) => environments.find((one) => one.id === id);
  const put = (id: string, change: Partial<DevelopmentEnvironment>) => {
    environments = environments.map((one) => (one.id === id ? { ...one, ...change } : one));
  };
  const download = (one: DevelopmentEnvironment) => {
    if (one.setup.kind === "ready" || one.setup.kind === "fetching") return;
    put(one.id, { setup: { kind: "fetching", received: 0, total: FAKE_IMAGE_BYTES } });
    changed();
  };
  const wireOf = ({ setup, sessions, ended, color, isRestartNeeded = false, ...one }: DevelopmentEnvironment) => ({
    ...one,
    ...(!start.isOlder && { color, restart_needed: isRestartNeeded }),
    apps: [...links].flatMap(([app, { ids }]) => (ids.includes(one.id) ? [app] : [])),
    sessions: sessions.map((session) => ({ ...session, environment: one.id })),
    ended: ended.map((session) => ({ ...session, cause: WIRE_CAUSES[session.cause] })),
    setup: setup.kind === "failed"
      ? { state: setup.kind, reason: WIRE_FAILURES[setup.reason] }
      : setup.kind === "fetching"
        ? { state: setup.kind, received: setup.received, total: setup.total, reason: setup.isWaitingForNetwork && WIRE_FAILURES.noNetwork }
        : setup.kind === "waiting" && setup.isMetered
          ? { state: setup.kind, reason: "metered" }
          : { state: setup.kind },
  });
  const serve = (call: FakeCall) => {
    const { app = "", environment, name, folders, image, color } = call.parameters as
      { app?: string; environment?: string; name?: string; folders?: string[]; image?: string; color?: string };
    const done = (answer: object = {}) => {
      changed();
      call.answer(answer);
    };
    const refused = (reason: string, field?: string) => call.fail("Refused", field === undefined ? { reason } : { reason, field });
    const isBadName = () => name === undefined || name.length === 0 || [...name].length > 64 || /\p{Cc}/u.test(name);
    /** The first folder that is refused, "" for none given. */
    const badFolder = () => (folders?.length ? folders.find((folder) => refusedFolders.includes(folder)) : "");
    if (start.isOlder && ["Images", "Apps", "SetColor", "Watch"].includes(call.method)) {
      return call.write(`${JSON.stringify({ error: "org.varlink.service.MethodNotFound", parameters: { method: `com.rougeos.Environments.${call.method}` } })}\0`);
    }
    switch (call.method) {
      case "Watch":
        if (!call.isFollowed) return call.fail("BadRequest");
        watchers.add(call);
        void call.left.then(() => watchers.delete(call));
        return call.progress({ change: changes });
      case "Images":
        return call.answer({ images: images.map(({ isDefault, ...one }) => ({ ...one, default: isDefault })), past: start.pastImages });
      case "Apps":
        return call.answer({ apps: [...linkableApps].sort() });
      case "List":
        return call.answer({ environments: environments.map(wireOf), ...(isDeveloperModeOn !== undefined && { dev_mode: isDeveloperModeOn }) });
      case "Links":
        return call.answer({ links: [...links].sort(([a], [b]) => (a < b ? -1 : 1)).map(([id, { ids, isRefused }]) => ({ app: id, environments: ids, refused: isRefused })) });
      case "Requests":
        return call.answer({ requests: requests.map((id) => ({ app: id, instance: "1", reason: "host_command" })) });
      case "Dismiss":
        requests = requests.filter((id) => id !== app);
        return done();
      case "Link":
      case "Answer": {
        if (environment !== undefined && !found(environment)) return refused("no_environment");
        const had = links.get(app)?.ids ?? [];
        const ids = environment === undefined || had.includes(environment) ? had : [...had, environment];
        links.set(app, { ids, isRefused: ids.length === 0 });
        requests = requests.filter((id) => id !== app);
        return done();
      }
      case "Unlink": {
        const had = links.get(app);
        const ids = environment === undefined ? [] : (had?.ids ?? []).filter((id) => id !== environment);
        const isRefused = environment !== undefined && !!had?.isRefused;
        if (ids.length === 0 && !isRefused) links.delete(app);
        else links.set(app, { ids, isRefused });
        return done();
      }
      case "Create": {
        if (isBadName()) return refused("name");
        const bad = badFolder();
        if (bad !== undefined) return refused("folder", bad || undefined);
        const asked = start.isOlder ? undefined : image;
        const chosen = asked === undefined ? defaultImage() : images.find((one) => one.id === asked)?.image;
        if (asked !== undefined && chosen === undefined) return refused("image");
        const id = (++made).toString(16).padStart(12, "f");
        environments = completed([{ id, name: name!, folders, image: chosen, setup: { kind: "waiting" } }], environments);
        return done({ environment: id });
      }
    }
    const one = found(environment);
    if (!one) return refused("no_environment");
    switch (call.method) {
      case "NewSession": {
        if (one.setup.kind !== "ready") {
          download(one);
          return refused("preparing");
        }
        const id = `session-${++made}`;
        put(one.id, { state: "running", sessions: [...one.sessions, { id, name: name ?? "shell", windows: 0, ...(one.folders[0] && { folder: one.folders[0] }) }] });
        return done({ session: id });
      }
      case "Rename":
        if (isBadName()) return refused("name");
        put(one.id, { name });
        return done();
      case "SetColor": {
        const known = ENVIRONMENT_COLORS.find((other) => other === color);
        if (!known) return refused("color");
        put(one.id, { color: known });
        return done();
      }
      case "SetFolders": {
        const bad = badFolder();
        if (bad !== undefined) return refused("folder", bad || undefined);
        const isRestartNeeded = one.state === "running";
        put(one.id, { folders, isRestartNeeded });
        return done({ restart_needed: isRestartNeeded });
      }
      case "Stop":
        put(one.id, { state: "stopped", isRestartNeeded: false, sessions: [], ...(one.setup.kind === "fetching" && { setup: { kind: "waiting" } }) });
        return done();
      case "Remove":
        environments = environments.filter((other) => other.id !== one.id);
        for (const [linked, { ids, isRefused }] of links) {
          const left = ids.filter((id) => id !== one.id);
          if (left.length === 0 && !isRefused) links.delete(linked);
          else links.set(linked, { ids: left, isRefused });
        }
        return done();
      case "Fetch":
        download(one);
        return call.answer({});
      default:
        return call.fail("BadRequest");
    }
  };
  const fake = await startFakeService({ interface: "com.rougeos.Environments", socket: { perPerson: ENVIRONMENTS_SOCKET } }, (call) => onCall(call, () => serve(call)));
  const path = join(fake.folder, ENVIRONMENTS_SOCKET);
  file = join(dirname(path), "requests");
  changed();
  const own = environmentsAt({ file, socket: { path } });
  return {
    folder: fake.folder, path, file, calls: fake.calls, stop: fake.stop,
    links: own.links, linksService: own.linksService, environments: own,
    developmentEnvironments: own.developmentEnvironments, developmentEnvironmentsService: own.developmentEnvironmentsService,
    set: (changes) => {
      images = changes.images ?? images;
      linkableApps = changes.linkableApps ?? linkableApps;
      environments = changes.environments ? completed(changes.environments) : environments;
      if (changes.links) {
        links.clear();
        for (const [app, ids] of Object.entries(changes.links)) links.set(app, { ids: [...ids], isRefused: ids.length === 0 });
      }
      requests = changes.requests ? [...changes.requests] : requests;
      refusedFolders = changes.refusedFolders ?? refusedFolders;
      isDeveloperModeOn = changes.isDeveloperModeOn ?? isDeveloperModeOn;
      changed();
    },
    setSetup: (environment, setup) => {
      const one = found(environment);
      if (!one) throw new Error(`the stand-in has no environment ${environment}`);
      put(environment, { setup });
      const word = (of: EnvironmentSetup) =>
        of.kind === "failed" ? `${of.kind} ${of.reason}` : of.kind === "fetching" && of.isWaitingForNetwork ? `${of.kind} offline` : of.kind;
      // The bytes alone change what is answered, and not the file.
      if (word(one.setup) !== word(setup)) changed();
      else told();
    },
  };
}

const FAKE_DEVELOPMENT: DevelopmentEnvironment = {
  id: "0123456789ab", name: "Development", color: "blue", folders: ["/home/ada/files/Projects"], state: "stopped", sessions: [], ended: [],
  image: "registry.example/development:1", setup: { kind: "ready" },
};
const FAKE_SERVER: DevelopmentEnvironment = { ...FAKE_DEVELOPMENT, id: "ba9876543210", name: "home-server", color: "orange" };
const FAKE_WORK: Environment = { id: FAKE_DEVELOPMENT.id, name: FAKE_DEVELOPMENT.name, color: FAKE_DEVELOPMENT.color };
const FAKE_HOME: Environment = { id: FAKE_SERVER.id, name: FAKE_SERVER.name, color: FAKE_SERVER.color };
const FAKE_EDITOR: AppLink = { id: "org.example.Editor", environments: [FAKE_WORK, FAKE_HOME], isRefused: false };

/** What `environmentLinksService` answers, for the fake controller of a canvas entry. */
export const fakeEnvironmentLinks: {
  readonly list: LinksRead;
  readonly refused: LinksRead;
  readonly noService: LinksRead;
  readonly notInstalled: LinkChange;
  readonly notKnown: LinkChange;
  readonly linkableApps: LinkableAppsRead;
} = {
  list: { kind: "read", environments: [FAKE_DEVELOPMENT, FAKE_SERVER], apps: [FAKE_EDITOR, { id: "org.example.Ide", environments: [], isRefused: true }] },
  refused: { kind: "refused", reason: "notInDevMode" },
  noService: { kind: "noService" },
  notInstalled: { kind: "refused", reason: "notInstalled" },
  notKnown: { kind: "notKnown" },
  linkableApps: { kind: "read", apps: [FAKE_EDITOR.id, "org.example.Ide"] },
};

/** What `developmentEnvironmentsService.images` answers, for the fake controller of a canvas entry. */
export const fakeEnvironmentImages: EnvironmentImagesRead = { kind: "read", images: FAKE_IMAGES, past: [] };

const fakeList = (setup: EnvironmentSetup): EnvironmentsRead => ({ kind: "read", environments: [{ ...FAKE_DEVELOPMENT, setup }] });

/** What `developmentEnvironmentsService` answers, for the fake controller of a canvas entry. */
export const fakeDevelopmentEnvironments: {
  readonly ready: EnvironmentsRead;
  readonly waiting: EnvironmentsRead;
  readonly fetching: EnvironmentsRead;
  readonly failed: EnvironmentsRead;
  readonly refused: EnvironmentsRead;
  readonly preparing: SessionStart;
  readonly folderRefused: EnvironmentChange;
} = {
  ready: fakeList({ kind: "ready" }),
  waiting: fakeList({ kind: "waiting" }),
  fetching: fakeList({ kind: "fetching", received: 120_000_000, total: FAKE_IMAGE_BYTES }),
  failed: fakeList({ kind: "failed", reason: "noNetwork" }),
  refused: { kind: "refused", reason: "notInDevMode" },
  preparing: { kind: "preparing" },
  folderRefused: { kind: "refused", reason: "folder", folder: "/home/ada/Desktop" },
};

/** What `folderChooser` says, for the fake controller of a canvas entry. */
export const fakeFolderChooser: {
  readonly available: FolderChooser;
  readonly unavailable: FolderChooser;
} = { available: { isAvailable: true }, unavailable: { isAvailable: false } };

/** A `chooseFolder` that answers what the entry says, and opens nothing. */
export function fakeChooseFolder(result: ChooseFolderResult): (options: ChooseFolderOptions) => Promise<ChooseFolderResult> {
  return async () => result;
}

/** A short list as a computer gives it, for a test or a canvas entry. */
export const FAKE_TIME_ZONES: readonly string[] = [
  "Africa/Cairo", "America/Argentina/Salta", "America/New_York", "Asia/Kolkata", "Asia/Tokyo", "Australia/Sydney",
  "Etc/UTC", "Europe/London", "Europe/Zurich",
];

export interface FakeComputerStart {
  /** Each starts unanswered and with nothing in force where it is left out. */
  readonly keyboard?: Remembered<ComputerKeyboard>;
  readonly language?: Remembered<string>;
  readonly timeZone?: Remembered<string>;
  readonly name?: ComputerName;
  /** What `computer.timeZones` says when read: a list of `FAKE_TIME_ZONES` where left out.
   *  `unknown`: no answer yet. */
  readonly timeZones?: TimeZoneList | { readonly kind: "unknown" } | { readonly kind: "noService" };
  /** The `appearance.settings` that are set; nothing is where it is left out. */
  readonly appearance?: Partial<AppearanceSettings>;
  /** `wallpaper.settings`; nobody has chosen where it is left out. */
  readonly wallpaper?: Partial<WallpaperSettings>;
  /** The color, `#rrggbb`, of each picture by the path that is written; one that is not here has
   *  none that is clear. */
  readonly pictureAccents?: Readonly<Record<string, string>>;
  /** How every write ends; a name that cannot be one ends `invalid` whatever is said here. */
  readonly result?: "done" | "refused" | "unavailable" | "notKept" | "unknown";
}

export interface FakeComputer {
  /** The writes that came, in order. */
  readonly writes: () => readonly { readonly question: "keyboard" | "language" | "timeZone" | "name" | "appearance" | "wallpaper"; readonly value: unknown }[];
  /** From now on: what is given is told as it stands, like a change that comes late or from
   *  elsewhere, and `result` is how the writes after it end. What is left out stays. */
  readonly set: (changes: FakeComputerStart) => Promise<void>;
  readonly stop: () => Promise<void>;
}

/** A stand-in for what the computer remembers, and for the look that setup asks with it: the app's
 *  own code reads and writes the `computer`, `appearance.settings` and `wallpaper.settings` sources
 *  as ever, from a helper that is this stand-in. Start it before the first watch of one of
 *  them, and end every watch before the next. It sets KIT_SYSTEM_HELPER, so no other helper family
 *  starts while it stands. */
export async function startFakeComputer(start: FakeComputerStart = {}): Promise<FakeComputer> {
  const folder = await mkdtemp(join(tmpdir(), "kit-computer-"));
  const plan = join(folder, "plan.json");
  let now: FakeComputerStart = { ...start, timeZones: start.timeZones ?? { kind: "listed", zones: FAKE_TIME_ZONES } };
  let turn = 0;
  // Put in its place whole: the stand-in reads it as soon as it is there.
  const put = async (told: readonly string[]) => {
    await writeFile(`${plan}.new`, JSON.stringify({ ...now, turn: turn++, told }));
    await rename(`${plan}.new`, plan);
  };
  await put([]);
  /** What the appearance's and the wallpaper's stand-ins share (fakeLookHelper.mjs). */
  const look = async (changes: FakeComputerStart, had: { appearance: object; wallpaper: object; pictureAccents: object }) => {
    await writeFile(`${plan}.look.new`, JSON.stringify({
      appearance: changes.appearance ?? had.appearance,
      wallpaper: changes.wallpaper ?? had.wallpaper,
      pictureAccents: changes.pictureAccents ?? had.pictureAccents,
    }));
    await rename(`${plan}.look.new`, `${plan}.look`);
  };
  await look(start, { appearance: {}, wallpaper: {}, pictureAccents: {} });
  const before = [process.env.KIT_SYSTEM_HELPER, process.env.KIT_FAKE_COMPUTER_PLAN] as const;
  process.env.KIT_SYSTEM_HELPER = fileURLToPath(new URL("./fakeSetupHelper.mjs", import.meta.url));
  process.env.KIT_FAKE_COMPUTER_PLAN = plan;
  return {
    writes: () => {
      let text = "";
      try {
        text = readFileSync(`${plan}.writes`, "utf8");
      } catch {}
      return text.split("\n").filter((line) => line !== "").map((line) => JSON.parse(line));
    },
    set: async (changes) => {
      now = { ...now, ...changes };
      if (changes.appearance ?? changes.wallpaper ?? changes.pictureAccents) await look(changes, JSON.parse(await readFile(`${plan}.look`, "utf8")));
      await put(Object.keys(changes).filter((key) => ["keyboard", "language", "timeZone", "name", "timeZones"].includes(key)));
    },
    stop: async () => {
      for (const [name, value] of [["KIT_SYSTEM_HELPER", before[0]], ["KIT_FAKE_COMPUTER_PLAN", before[1]]] as const) {
        if (value === undefined) delete process.env[name];
        else process.env[name] = value;
      }
      await rm(folder, { recursive: true, force: true });
    },
  };
}

export interface FakeNetworkStart {
  /** The state file as the service writes it: Wi-Fi on and joined to nothing if not given. */
  readonly state?: Readonly<Record<string, unknown>>;
  /** What `Look` lists, as the service says each. */
  readonly seen?: readonly Readonly<Record<string, unknown>>[];
  /** Takes a call in place of the usual end; `serve` gives that. */
  readonly onCall?: (call: FakeCall, serve: () => Promise<void>) => void;
}

export interface FakeNetwork {
  /** `network`, asked of this stand-in. */
  readonly network: Network;
  /** Its state file and its socket. */
  readonly file: string;
  readonly socket: string;
  /** The calls that came, by method, in order. */
  readonly calls: () => readonly string[];
  /** How many look around now. */
  readonly lookers: () => number;
  /** The file is put in its place whole: a state, or a text as it is. `undefined` removes it. */
  readonly setState: (state: Readonly<Record<string, unknown>> | string | undefined) => Promise<void>;
  /** The service ends, with its socket; its folder and file stay. */
  readonly end: () => Promise<void>;
  /** It is there again. */
  readonly start: () => Promise<void>;
  /** Ends it for good, and removes its folder. */
  readonly stop: () => Promise<void>;
}

/** A stand-in for the network service. As the real one does, it writes the file before it answers: a
 *  join puts the network into `joined`, `Leave` takes it out, `SetWifi` turns Wi-Fi on or off. */
export async function startFakeNetwork(options: FakeNetworkStart = {}): Promise<FakeNetwork> {
  const { seen = [], onCall = (_, serve) => void serve() } = options;
  const folder = await mkdtemp(join(tmpdir(), "kit-"));
  const file = join(folder, "network", "state.json");
  const socket = join(folder, "service");
  const calls: string[] = [];
  const lookers = new Set<FakeCall>();
  let now: Readonly<Record<string, unknown>> = options.state
    ?? { version: 1, kept: true, saved: 1, internet: "offline", cable: "none", wifi: { on: true } };
  let service: FakeService | undefined;

  const setState = async (state: Readonly<Record<string, unknown>> | string | undefined) => {
    if (state === undefined) return rm(file, { force: true });
    if (typeof state !== "string") now = state;
    await mkdir(dirname(file), { recursive: true });
    await writeFile(`${file}.new`, typeof state === "string" ? state : JSON.stringify(state));
    await rename(`${file}.new`, file);
  };

  const serve = async (call: FakeCall) => {
    const { on, name, network: savedId } = call.parameters;
    if (call.method === "Look") return call.progress({ networks: seen, is_looking: false, is_complete: true });
    if (call.method === "ListSaved") {
      const networks = seen.filter((one) => one.network !== undefined);
      return call.answer({ networks: networks.map(({ network, security }) => ({ network, security, join_by_itself: true })), revision: 1 });
    }
    const wifi = now.wifi as Readonly<Record<string, unknown>> | undefined;
    const change = (changed: object) => setState({ ...now, wifi: { ...wifi, ...changed } });
    if (call.method === "SetWifi") {
      await change({ on, joined: undefined });
      return call.answer({});
    }
    if (call.method === "Leave") {
      await change({ joined: undefined, joining: undefined });
      return call.answer({});
    }
    const target = seen.find((one) => (savedId === undefined ? (one.name as { bytes: string }).bytes === name : one.network === savedId));
    if (target === undefined) return call.fail("NotJoined", { reason: "out_of_reach" });
    const id = (target.network as string | undefined) ?? "0a1b2c3d";
    await change({ joined: { name: target.name, security: target.security, bars: target.bars, network: id } });
    call.answer(call.method === "Join" ? { network: id, password_saved: true } : { password_saved: true });
  };

  const start = async () => {
    service = await startFakeService({ interface: "com.rougeos.Network", socket: { path: "" } }, (call) => {
      calls.push(call.method);
      if (call.method === "Look") {
        lookers.add(call);
        void call.left.then(() => lookers.delete(call));
      }
      onCall(call, () => serve(call));
    }, folder);
  };
  const end = async () => {
    await service?.stop();
    service = undefined;
  };
  await setState(now);
  await start();
  return {
    network: networkAt({ file, socket }), file, socket, setState, end, start,
    calls: () => calls,
    lookers: () => lookers.size,
    stop: async () => {
      await end();
      await rm(folder, { recursive: true, force: true });
    },
  };
}

/** A recovery key that is made up, for a canvas entry that shows one (`RecoveryKeyText`). */
export function fakeRecoveryKey(text: string): RecoveryKeyHandle {
  return new RecoveryKey(text);
}

/** As a page that draws the key: a test with no window says so before `confirm`, which is refused as
 *  `notShown` for a key that was never on screen. Of a stand-in's key alone. */
export function showRecoveryKey(key: RecoveryKeyHandle): void {
  key.wire();
}

export interface FakeAccounts {
  /** `accounts`, read from this stand-in's file. */
  readonly accounts: Accounts;
  /** `accountsService`, asked of this stand-in. */
  readonly service: AccountsService;
  readonly file: string;
  /** The calls that came, by method, in order. */
  readonly calls: readonly string[];
  /** The file is put in its place whole: a list as the service writes it, or a text as it is.
   *  `undefined` removes it. */
  readonly setList: (list: Readonly<Record<string, unknown>> | string | undefined) => Promise<void>;
  readonly stop: () => Promise<void>;
}

/** The usual end of a call: the file is written, then the call answered. `isLost`: the connection closes
 *  in place of the answer. */
export type FakeAccountsServe = (how?: { readonly isLost: boolean }) => Promise<void>;

type AccountRow = Readonly<Record<string, unknown>>;

// The form accepted by Accounts (record.rs). Availability depends on the installed image.
function isLocale(value: unknown): boolean {
  return typeof value === "string" && value.length <= 128 && !value.includes("..") && /^[a-z0-9][a-z0-9_.@-]*$/i.test(value);
}

/** A stand-in for the accounts service: its file and its socket. With no `list`, the file's folder is not
 *  there, as on a system without the service.
 *
 *  A call ends as `changed` for another revision than the row has. SetAppDataChanges follows the
 *  pre-prompt rules for permission, unchanged values and older revisions. Change checks the languages
 *  and formats and keeps the revision when nothing changes. `Protect` and `Unprotect` switch the row's
 *  `advanced_protection` and add the event to its own. `SetPassword` where an administrator had or may have
 *  had the password ends that and adds `own_password`, as for the password before: the recovery key in its
 *  place is not told apart. Other calls check no rights: a test gives the
 *  refusals of a new password and of advanced protection (`protected`, `own_keys`, `needs_sign_in` with its
 *  `account`, `wrong` for a recovery key) by `call.fail`, and what Ann or Ben sees by its list.
 *  A test that wants another end takes the call in `onCall`: `call.fail`
 *  (`Refused` with its `reason`, `NotKnown`, `NotYet`), `call.close`, nothing at all for an end that never
 *  comes, or `serve` for the usual one.
 *
 *  No password reaches it: a call that takes one goes to it without a native part, with no more of a field
 *  than whether something was typed. So `noPassword` and `notSame`, which come from the fields, are not
 *  played here.
 *
 *  `Change` keeps the privacy answers and ends a personal setup as the service does, and notes a change of
 *  privacy among the row's events. `isWithoutPrivacy`: a system from before them, which cannot read a call
 *  that names either. */
export async function startFakeAccounts(
  list?: Readonly<Record<string, unknown>> | string,
  onCall: (call: FakeCall, serve: FakeAccountsServe) => void = (_, serve) => void serve(),
  { isWithoutPrivacy = false }: { readonly isWithoutPrivacy?: boolean } = {},
): Promise<FakeAccounts> {
  const folder = await mkdtemp(join(tmpdir(), "kit-"));
  const file = join(folder, "accounts-list", "1000.json");
  let now = list;
  let added = 0;
  /** What waits for `Confirm`, by the connection that asked for the key (`FakeCall.left`). */
  const waiting = new Map<Promise<void>, () => Promise<object | string>>();
  const setList: FakeAccounts["setList"] = async (next) => {
    now = next;
    if (next === undefined) return rm(file, { force: true });
    await mkdir(dirname(file), { recursive: true });
    await writeFile(`${file}.new`, typeof next === "string" ? next : JSON.stringify(next));
    await rename(`${file}.new`, file);
  };

  const serve = async (call: FakeCall, isLost: boolean) => {
    const answer = (parameters: object) => (isLost ? call.close() : call.answer(parameters));
    const refuse = (reason: string) => call.fail("Refused", { reason });
    if (typeof now !== "object") return refuse("failed");
    const rows = now.accounts as readonly AccountRow[];
    const put = (accounts: readonly AccountRow[]) => setList({ ...(now as object), accounts });
    const given = call.parameters;
    if (isWithoutPrivacy && (given.privacy !== undefined || given.personal_setup !== undefined)) return call.fail("BadRequest");
    // As the service: the key first, and nothing until `Confirm` on the same connection.
    const offer = (confirmed: () => Promise<object | string>) => {
      waiting.set(call.left, confirmed);
      void call.left.then(() => waiting.delete(call.left));
      return answer({ recovery_key: "cbdefghi-jklnrtuv-cbdefghi-jklnrtuv-cbdefghi-jklnrtuv-cbdefghi-jklnrtuv" });
    };
    if (call.method === "Confirm") {
      const confirmed = waiting.get(call.left);
      waiting.delete(call.left);
      const end = confirmed ? await confirmed() : "changed";
      return typeof end === "string" ? refuse(end) : answer(end);
    }
    if (call.method === "Add") {
      return offer(async () => {
        // The list as it is now: something may have come in between.
        const rows = (now as { readonly accounts: readonly AccountRow[] }).accounts;
        const id = `00000000-0000-4000-8000-${String(++added).padStart(12, "0")}`;
        await put([...rows, {
          account: id, revision: 1, own: false, name: given.name, display_name: given.display_name,
          administrator: given.administrator, signed_in: false, may: [],
        }]);
        return { account: id, revision: 1 };
      });
    }
    const row = rows.find((one) => (given.account === undefined ? one.own === true : one.account === given.account));
    if (call.method === "SetDevMode") {
      if (row?.administrator !== true) return refuse("not_allowed");
      // Off takes any revision.
      if (given.dev_mode === true && row.revision !== given.revision) return refuse("changed");
      if ((row.dev_mode ?? false) === given.dev_mode) return answer({ revision: row.revision });
      const revision = (row.revision as number) + 1;
      await put(rows.map((one) => (one === row ? { ...row, revision, dev_mode: given.dev_mode } : one)));
      return answer({ revision });
    }
    if (call.method === "SetAppDataChanges") {
      const admin = rows.some((one) => one.own && one.administrator);
      const on = given.app_data_changes;
      if (!admin && (!row?.own || on)) return refuse("not_allowed");
      if (!row) return refuse("changed");
      if ((row.app_data_changes ?? false) === on) return answer({ revision: row.revision });
      if (on && row.revision !== given.revision) return refuse("changed");
      const revision = (row.revision as number) + 1;
      const may = admin ? row.may : (row.may as string[]).filter((word) => word !== "app_data_changes");
      const updated = { ...row, revision, app_data_changes: on, may };
      await put(rows.map((one) => (one === row ? updated : one)));
      return answer({ revision });
    }
    if (row === undefined || row.revision !== given.revision) return refuse("changed");
    // The row with what happened, as the service notes it.
    const noted = (own: AccountRow, what: string) => {
      const time = Math.floor(Date.now() / 1000);
      const events = (own.events ?? []) as readonly AccountRow[];
      const counts = (own.event_counts ?? []) as readonly AccountRow[];
      const count = counts.find((one) => one.what === what);
      return {
        ...own,
        events: [{ what, time, new: true }, ...events],
        event_counts: [...counts.filter((one) => one !== count), { what, count: ((count?.count ?? 0) as number) + 1, last: time }],
      };
    };
    const protection = (own: AccountRow, isOn: boolean) => ({
      ...noted(own, isOn ? "protection_on" : "protection_off"),
      revision: (own.revision as number) + 1, advanced_protection: isOn,
    });
    if (call.method === "NewRecoveryKey" || call.method === "Protect") {
      return offer(async () => {
        const rows = (now as { readonly accounts: readonly AccountRow[] }).accounts;
        const own = rows.find((one) => one.own === true);
        if (own === undefined || own.revision !== given.revision) return "changed";
        const next = call.method === "Protect" ? protection(own, true) : { ...own, revision: (own.revision as number) + 1 };
        await put(rows.map((one) => (one === own ? next : one)));
        return { account: own.account as string, revision: next.revision };
      });
    }
    if (call.method === "Unprotect") {
      if (row.advanced_protection !== true) return answer({ revision: row.revision });
      const next = protection(row, false);
      await put(rows.map((one) => (one === row ? next : one)));
      return answer({ revision: next.revision });
    }
    if (call.method === "RemoveOwn") return answer({});
    if (call.method === "Remove") {
      await put(rows.filter((one) => one !== row));
      return answer({});
    }
    const next: Record<string, unknown> = { ...row, revision: (given.revision as number) + 1 };
    const known = (row.known_to_administrator ?? []) as readonly string[];
    if (call.method === "SetPassword" && known.some((word) => word !== "recovery_key")) {
      const left = known.filter((word) => word === "recovery_key");
      Object.assign(next, noted(next, "own_password"), { known_to_administrator: left.length ? left : undefined });
    }
    if (call.method === "SetAdministrator") {
      next.administrator = given.administrator;
      if (given.administrator === false) delete next.dev_mode;
    }
    if (call.method === "Change") {
      const { display_name: displayName, language, more_languages: moreLanguages, formats, keyboard } = given as {
        display_name?: string; language?: string; more_languages?: readonly string[]; formats?: string; keyboard?: { layout: string };
      };
      const invalid = (field: string) => call.fail("Refused", { reason: "value", field });
      if (language !== undefined && language !== "" && !isLocale(language)) return invalid("language");
      if (moreLanguages !== undefined && (!Array.isArray(moreLanguages) || moreLanguages.length > 8 || !moreLanguages.every(isLocale))) {
        return invalid("more_languages");
      }
      if (formats !== undefined && formats !== "" && !isLocale(formats)) return invalid("formats");
      if (displayName !== undefined) next.display_name = displayName;
      // The file leaves out a setting that was reset.
      if (language !== undefined) next.language = language || undefined;
      if (moreLanguages !== undefined) next.more_languages = moreLanguages.length ? [...moreLanguages] : undefined;
      if (formats !== undefined) next.formats = formats || undefined;
      if (keyboard !== undefined) next.keyboard = keyboard.layout ? keyboard : undefined;
      if (given.privacy !== undefined) {
        const privacy = privacyAfter(row.privacy, given.privacy);
        if ("refused" in privacy) return invalid(privacy.refused);
        next.privacy = Object.keys(privacy.after).length ? privacy.after : undefined;
      }
      if (given.personal_setup !== undefined) {
        if (given.personal_setup !== "") return invalid("personal_setup");
        delete next.personal_setup;
      }
      if (!next.language && (next.more_languages as readonly string[] | undefined)?.length) return invalid("language");
      if (Object.keys(given).every((key) => key === "revision" || isDeepStrictEqual(row[key], next[key]))) {
        return answer({ revision: row.revision });
      }
      if (!isDeepStrictEqual(row.privacy, next.privacy)) Object.assign(next, noted(next, "privacy_changed"));
    }
    await put(rows.map((one) => (one === row ? next : one)));
    answer({ revision: next.revision });
  };

  if (list !== undefined) await setList(list);
  const service = await startFakeService(
    { interface: "com.rougeos.Accounts", socket: { path: "" } },
    (call) => onCall(call, (how) => serve(call, how?.isLost === true)),
    folder,
  );
  const source = listAt(file);
  return {
    accounts: { list: source.list, read: source.read },
    service: accountsServiceOver({ path: join(folder, "service") }, undefined, source.reread),
    file, calls: service.calls, setList,
    stop: async () => {
      await service.stop();
      await rm(folder, { recursive: true, force: true });
    },
  };
}

export interface FakeDiskVolume {
  /** Its label; none where it has none. */
  readonly name?: string;
  readonly fileSystem?: string;
  readonly size?: number;
  readonly state?: "closed" | "encrypted" | "not_readable" | "failed";
}

export interface FakeDisk {
  /** Its maker and model; none where it does not say. */
  readonly name?: string;
  readonly kind?: "stick" | "disk" | "card" | "optical";
  readonly size?: number;
  readonly volumes?: readonly FakeDiskVolume[];
}

/** Another account that has a disk open beside the one that asks. */
export interface FakeDiskOther {
  /** Its sign-in name. */
  readonly name: string;
  /** The volumes that it holds: an eject ends `busy` on them. */
  readonly holds?: readonly string[];
}

export interface FakeDisks {
  /** What an app takes as `disks`, asked of this stand-in. */
  readonly disks: Disks;
  /** Where the opened volumes' folders are, one for each opening. */
  readonly folder: string;
  /** The calls that came, by method, in order. */
  readonly calls: readonly string[];
  /** Returns the disk's `attachment`. Its volumes are that with `-p1`, `-p2` and so on. */
  readonly plugIn: (disk?: FakeDisk) => string;
  /** Taken out without an eject. */
  readonly unplug: (attachment: string) => void;
  /** Who else has the disk open, all of them, in the order of their openings; `[]` for nobody. Of an
   *  older service the first has it alone: it lists no volumes, and what is asked of it is refused. */
  readonly setOthers: (attachment: string, others: readonly FakeDiskOther[]) => void;
  /** Another account ejects the disk, as `disks.eject` would: `askedByOther` is their name. It ends
   *  when the eject has, after `finish` where one is held. A `disks.eject` meanwhile waits for it. */
  readonly otherEjects: (attachment: string, name: string) => Promise<void>;
  /** A volume that the one who asks holds: an eject of its disk ends `busy` until this is taken back. */
  readonly setBusy: (volume: string, isBusy: boolean) => void;
  /** The next eject ends `failed`. */
  readonly failNextEject: () => void;
  /** The next eject stays under way, with `closing` in the file, until `finish`. */
  readonly holdEject: () => { readonly finish: () => void };
  /** The next call is done, and its connection closed without a reply. */
  readonly loseReply: () => void;
  /** The next call is left alone until `release`, then done. */
  readonly holdCall: () => { readonly release: () => void };
  /** What follows `disks.state` is told nothing until `release`, then how things are by then: a watch
   *  that is late. The file goes on, and so do the calls. */
  readonly holdState: () => { readonly release: () => void };
  /** `soon`: the open volume is about to be closed. `closed`: it was closed for that. `undefined`:
   *  the rest is given up. Any other word is a newer service's. It throws at `soon` where an `open` of
   *  the opening did not say `canRest`. */
  readonly setRest: (volume: string, rest: string | undefined) => void;
  /** Says of the disk what the stand-in would not by itself, until it writes the file next.
   *  `undefined`: nothing, as an older service. */
  readonly setTakingOut: (attachment: string, takingOut: { readonly now: string; readonly why?: string } | undefined) => void;
  /** The service starts again: both lists are empty, and each open volume has another number. */
  readonly restart: () => void;
  readonly stop: () => Promise<void>;
}

type Json = Record<string, any>;

/** A stand-in for the disk service (`disks`): it writes the state file before it answers, as the real
 *  one does. Its folders are no mounts, so the check for one is `isMountRoot`, which says yes unless
 *  a test says otherwise. */
export async function startFakeDisks(
  { isMountRoot = async () => true, isOlderService = false }: Pick<DisksPlaces, "isMountRoot"> & {
    /** One that knows no rest, does not say whether a disk can be taken out, and gives a disk to one
     *  person at a time. */
    readonly isOlderService?: boolean;
  } = {},
): Promise<FakeDisks> {
  const folder = await mkdtemp(join(tmpdir(), "kit-"));
  const file = join(folder, "state.json");
  let count = 1000;
  let now: { disks: Json[]; ejected: Json[]; vanished: Json[] } = { disks: [], ejected: [], vanished: [] };
  const busy = new Set<string>();
  /** By attachment. */
  const others = new Map<string, readonly FakeDiskOther[]>();
  const othersOf = (attachment: string) => others.get(attachment) ?? [];
  /** The ejects under way, by attachment. */
  const ejecting = new Map<string, Promise<Json>>();
  /** The openings that may rest: each `open` of them agreed. */
  const restable = new Map<number, boolean>();
  /** The disks of which not everything may have been written. */
  const unsettled = new Set<string>();
  let isFailing = false;
  let isLosing = false;
  let held: Promise<void> | undefined;
  let ejectHeld: Promise<void> | undefined;

  /** `taking_out` as the service keeps it: a new `since` at each change of `now`. */
  const takingOutOf = (disk: Json, told?: { readonly now: string; readonly why?: string }) => {
    const isInUse = othersOf(disk.attachment).length > 0 || disk.volumes.some((v: Json) => v.opening !== undefined);
    const now = told?.now ?? (isInUse ? "not_safe" : unsettled.has(disk.attachment) ? "not_known" : "safe");
    const why = told ? told.why : isInUse ? "open" : undefined;
    const since = disk.taking_out?.now === now ? disk.taking_out.since : ++count;
    disk.taking_out = { now, since, ...(why !== undefined && { why }) };
  };

  const write = (told?: { readonly disk: Json; readonly takingOut: { readonly now: string; readonly why?: string } | undefined }) => {
    for (const disk of now.disks) {
      if (isOlderService || (told?.disk === disk && !told.takingOut)) delete disk.taking_out;
      else takingOutOf(disk, told?.disk === disk ? told.takingOut : undefined);
    }
    const disks = now.disks.map((disk) => {
      const names = othersOf(disk.attachment).map((other) => other.name);
      if (!names.length) return disk;
      return isOlderService ? { ...disk, used_by: names[0], volumes: [] } : { ...disk, used_by: names[0], also_open_for: names };
    });
    const can = isOlderService ? undefined : ["shared_open"];
    writeFileSync(`${file}.new`, JSON.stringify({ version: 1, written: ++count, can, ...now, disks }));
    renameSync(`${file}.new`, file);
  };
  write();

  const named = (name: string | undefined) => (name === undefined ? {} : { name: { text: name, is_exact: true } });
  const everyDisk = () => [...now.disks, ...now.ejected, ...now.vanished];
  /** The first number that no other of the same name has. */
  const numberFor = (name: string | undefined, others: readonly Json[]) => {
    let number = 1;
    while (others.some((other) => other.name?.text === name && other.number === number)) number++;
    return number;
  };
  const labelsOf = (disk: Json) => disk.volumes.map(({ volume, name, number, size }: Json) => ({ volume, name, number, size }));
  const formerOf = ({ attachment, name, number, kind, size, volumes }: Json) =>
    ({ attachment, name, number, kind, size, volumes: labelsOf({ volumes }) });
  const close = (volume: Json) => {
    volume.state = "closed";
    delete volume.opening;
    delete volume.folder;
    delete volume.rest;
  };

  const open = async (call: FakeCall, id: string) => {
    const { rests } = call.parameters;
    if (isOlderService && rests !== undefined) return call.fail("BadRequest", {});
    const disk = now.disks.find((d) => d.volumes.some((v: Json) => v.volume === id));
    const volume = disk?.volumes.find((v: Json) => v.volume === id);
    const refused = !volume ? "gone" : isOlderService && othersOf(disk!.attachment).length ? "in_use" : disk!.closing ? "closing"
      : volume.state === "encrypted" || volume.state === "not_readable" ? volume.state : undefined;
    if (refused) return call.fail("Refused", { reason: refused });
    if (volume.state !== "open") {
      const opening = ++count;
      const at = join(folder, `${id}-${opening}`);
      mkdirSync(at);
      Object.assign(volume, { state: "open", opening, folder: at });
      delete volume.rest;
      restable.set(opening, rests === true);
      unsettled.delete(disk!.attachment);
      write();
    } else if (rests !== true) restable.set(volume.opening, false);
    call.answer({ opening: volume.opening, folder: volume.folder });
  };

  /** One eject, from `closing` in the file to its entry. `by`: another account asked for it. The
   *  answer is what a reply and a NotEjected say. */
  const runEject = async (disk: Json, by?: string): Promise<Json> => {
    const { attachment } = disk;
    const eject = ++count;
    const asked = { eject, ...(by !== undefined && { asked_by_other: by }) };
    disk.closing = { ...asked, asked_by: "person", written: 0 };
    for (const volume of disk.volumes) {
      if (volume.state === "open") volume.state = "closing";
      delete volume.rest;
    }
    write();
    const wait = ejectHeld;
    ejectHeld = undefined;
    await wait;
    // Taken out meanwhile: `unplug` has said so.
    if (!now.disks.includes(disk)) return { ...asked, reason: "gone" };
    const holders = othersOf(attachment).filter((other) => other.holds?.length);
    const isMine = (v: Json) => busy.has(v.volume) && v.state === "closing";
    const stillHeld = disk.volumes
      .filter((v: Json) => isMine(v) || holders.some((other) => other.holds!.includes(v.volume)))
      .map((v: Json) => v.volume);
    for (const volume of disk.volumes) {
      if (isMine(volume)) volume.state = "open";
      else if (volume.state === "closing") close(volume);
    }
    delete disk.closing;
    const end = stillHeld.length ? "busy" : isFailing ? "failed" : "done";
    isFailing = false;
    // Who holds nothing has it open no more.
    others.set(attachment, end === "busy" ? holders : []);
    if (end === "failed") unsettled.add(attachment);
    else if (end === "done") unsettled.delete(attachment);
    const said = {
      ...asked,
      ...(end === "busy" && holders.length && { held_by: holders.map((other) => other.name) }),
      ...(end === "done" && { power: disk.kind === "card" ? "on" : "off" }),
    };
    const entry = { ...formerOf(disk), ...said, asked_by: "person", end, ...(end === "busy" && { busy: stillHeld }) };
    now.ejected = [...now.ejected.filter((e) => e.attachment !== attachment), entry].slice(-20);
    if (entry.power === "off") now.disks = now.disks.filter((d) => d !== disk);
    write();
    return end === "done" ? said : { ...said, reason: end, ...(end === "busy" && { volumes: stillHeld }) };
  };

  /** The eject under way of this disk, or a new one. */
  const ejectOnce = (disk: Json, by?: string) => {
    let under = ejecting.get(disk.attachment);
    if (!under) {
      under = runEject(disk, by).finally(() => ejecting.delete(disk.attachment));
      ejecting.set(disk.attachment, under);
    }
    return under;
  };

  const eject = async (call: FakeCall, attachment: string) => {
    const disk = now.disks.find((d) => d.attachment === attachment);
    if (!disk) return call.fail("Refused", { reason: "gone" });
    if (isOlderService && othersOf(attachment).length) return call.fail("Refused", { reason: "in_use" });
    const answer = await ejectOnce(disk);
    if (answer.reason !== undefined) call.fail("NotEjected", answer);
    else call.answer(answer);
  };

  const service = await startFakeService({ interface: "com.rougeos.Disks", socket: { perPerson: "disks" } }, (call) => {
    void (async () => {
      const wait = held;
      held = undefined;
      await wait;
      let asked = call;
      if (isLosing) {
        isLosing = false;
        asked = { ...call, answer: () => call.close(), fail: () => call.close() };
      }
      if (call.method === "Open") await open(asked, String(call.parameters.volume));
      else await eject(asked, String(call.parameters.attachment));
    })();
  }, folder);

  const hold = () => {
    let release = () => {};
    const promise = new Promise<void>((resolve) => { release = resolve; });
    return { promise, release };
  };

  const real = disksAt({ file, socket: join(folder, "disks"), isMountRoot });
  let isStateHeld = false;
  /** By follower, the last that it was not told. */
  const untold = new Map<object, () => void>();
  const observe: Disks["state"]["observe"] = (onValue, onNoService, onUnknown) => {
    const follower = {};
    const tell = (told: () => void) => void (isStateHeld ? untold.set(follower, told) : told());
    const end = real.state.observe((value) => tell(() => onValue(value)), () => tell(onNoService), () => tell(onUnknown));
    return () => {
      untold.delete(follower);
      end();
    };
  };

  return {
    disks: { ...real, state: { ...real.state, observe } },
    folder,
    calls: service.calls,
    plugIn: ({ name, kind = "stick", size = 16_000_000_000, volumes = [{}] } = {}) => {
      const attachment = `fake-${++count}`;
      const others = () => everyDisk().flatMap((d) => d.volumes);
      const made: Json[] = [];
      volumes.forEach((volume, i) => {
        made.push({
          volume: `${attachment}-p${i + 1}`, ...named(volume.name), number: numberFor(volume.name, [...others(), ...made]),
          file_system: volume.fileSystem ?? "exfat", size: volume.size ?? size, state: volume.state ?? "closed",
        });
      });
      now.disks.push({ attachment, ...named(name), number: numberFor(name, everyDisk()), kind, size, volumes: made });
      write();
      return attachment;
    },
    unplug: (attachment) => {
      const disk = now.disks.find((d) => d.attachment === attachment);
      if (!disk) return;
      now.disks = now.disks.filter((d) => d !== disk);
      const wasOpen = othersOf(attachment).length > 0 || disk.volumes.some((v: Json) => v.opening !== undefined);
      if (disk.closing) {
        now.ejected = [...now.ejected.filter((e) => e.attachment !== attachment),
          { ...formerOf(disk), eject: disk.closing.eject, asked_by: "person", asked_by_other: disk.closing.asked_by_other, end: "gone" }]
          .slice(-20);
      }
      now.vanished = [...now.vanished, {
        ...formerOf(disk), vanished: ++count, was_open: wasOpen, was_writing: wasOpen ? "not_known" : "no", during_sleep: false,
      }].slice(-20);
      write();
    },
    setOthers: (attachment, list) => {
      if (!now.disks.some((d) => d.attachment === attachment)) throw new Error("No such disk");
      others.set(attachment, list);
      write();
    },
    otherEjects: async (attachment, name) => {
      const disk = now.disks.find((d) => d.attachment === attachment);
      if (!disk) throw new Error("No such disk");
      await ejectOnce(disk, name);
    },
    setBusy: (volume, isBusy) => void (isBusy ? busy.add(volume) : busy.delete(volume)),
    failNextEject: () => { isFailing = true; },
    holdEject: () => {
      const { promise, release } = hold();
      ejectHeld = promise;
      return { finish: release };
    },
    loseReply: () => { isLosing = true; },
    holdCall: () => {
      const { promise, release } = hold();
      held = promise;
      return { release };
    },
    holdState: () => {
      isStateHeld = true;
      return { release: () => {
        isStateHeld = false;
        const late = [...untold.values()];
        untold.clear();
        for (const told of late) told();
      } };
    },
    setRest: (id, rest) => {
      const volume = now.disks.flatMap((d) => d.volumes).find((v) => v.volume === id);
      if (!volume) throw new Error("No such volume");
      if (rest === "soon" && !restable.get(volume.opening)) throw new Error("This opening did not agree to rest");
      if (rest === "closed") close(volume);
      if (rest === undefined) delete volume.rest;
      else volume.rest = rest;
      write();
    },
    setTakingOut: (attachment, takingOut) => {
      const disk = now.disks.find((d) => d.attachment === attachment);
      if (disk) write({ disk, takingOut });
    },
    restart: () => {
      for (const volume of now.disks.flatMap((d) => d.volumes)) delete volume.rest;
      now.ejected = [];
      now.vanished = [];
      for (const volume of now.disks.flatMap((d) => d.volumes)) if (volume.opening !== undefined) volume.opening = ++count;
      write();
    },
    stop: async () => {
      await service.stop();
      await rm(folder, { recursive: true, force: true });
    },
  };
}

export interface FakeBluetoothSockets extends FakeBluetoothControls {
  /** `bluetooth`, asked of this stand-in. */
  readonly bluetooth: Bluetooth;
  /** Its state file and its socket. */
  readonly file: string;
  readonly socket: string;
  /** The file is put in its place whole, as a text. `undefined` removes it. */
  readonly setFile: (text: string | undefined) => Promise<void>;
  /** The service ends, with its socket; its folder and file stay. */
  readonly end: () => Promise<void>;
  /** It is there again. */
  readonly start: () => Promise<void>;
  /** Ends it for good, and removes its folder. */
  readonly stop: () => Promise<void>;
}

/** The stand-in of `fakeBluetooth` behind a real state file and socket. It writes the file before it
 *  answers a call that changes it. */
export async function startFakeBluetooth(options: FakeBluetoothStart = {}): Promise<FakeBluetoothSockets> {
  const folder = await mkdtemp(join(tmpdir(), "kit-"));
  const file = join(folder, "bluetooth", "state.json");
  const socket = join(folder, "service");
  mkdirSync(dirname(file));
  const put = (text: string) => {
    writeFileSync(`${file}.new`, text);
    renameSync(`${file}.new`, file);
  };
  const { serve, stateText, ...controls } = fakeBluetoothService(options, () => put(stateText()));
  let service: FakeService | undefined;
  const start = async () => {
    service = await startFakeService({ interface: "com.rougeos.Bluetooth", socket: { path: "" } }, serve, folder);
  };
  const end = async () => {
    await service?.stop();
    service = undefined;
  };
  put(stateText());
  await start();
  return {
    ...controls,
    bluetooth: bluetoothAt({ file, socket }), file, socket, end, start,
    setFile: async (text) => {
      if (text === undefined) return rm(file, { force: true });
      put(text);
    },
    stop: async () => {
      await end();
      await rm(folder, { recursive: true, force: true });
    },
  };
}

/** A question as the service writes it. */
export interface FakeQuestion {
  readonly number: string;
  readonly kind: "first" | "update" | "alone";
  readonly id: string;
  readonly name: string;
  readonly name_from: "source" | "app";
  readonly source: string;
  readonly maker: "ours" | "confirmed" | "not_confirmed";
  readonly publisher?: string;
  readonly is_packaged_by_source?: boolean;
  readonly risks: readonly string[];
  readonly running: boolean;
  readonly token?: string;
  readonly permissions: readonly { readonly word: string; readonly on: boolean; readonly reason?: string; readonly folders?: readonly { readonly name: string; readonly level: string }[] }[];
}

export interface FakePermissions {
  /** `permissionQuestions`, asked of this stand-in. */
  readonly questions: PermissionQuestions;
  /** XDG_RUNTIME_DIR for the desktop's piece under test. */
  readonly folder: string;
  /** Puts a question in the place of the one that stands, and returns its number. What `question` does
   *  not say is a first start of a confirmed app that asks for your files. */
  readonly ask: (question?: Partial<Omit<FakeQuestion, "number">>) => string;
  /** The question that stands. */
  readonly standing: () => FakeQuestion | undefined;
  /** Nobody waits for it any more, as when its app was removed. */
  readonly takeBack: () => void;
  /** The number whose `Shown` came, while that question stands. */
  readonly shown: () => string | undefined;
  /** Each answer that was kept, and each close, in order. */
  readonly said: readonly ({ readonly number: string; readonly answers: unknown } | { readonly number: string; readonly isClosed: true })[];
  /** True: an answer is not kept (`Failed`), and the question stands. */
  readonly refuse: (isRefused: boolean) => void;
  readonly followers: () => number;
  /** `deviceUses`, asked of this stand-in. */
  readonly uses: OwnSource<readonly DeviceUse[]>;
  /** Who records from now on, told to each that follows: nobody at first. `undefined`: not known, as
   *  when the rule beside the sound server is not there, until a next list. */
  readonly record: (uses: readonly FakeUse[] | undefined) => void;
  /** The calls that came, by method, in order. */
  readonly calls: readonly string[];
  readonly stop: () => Promise<void>;
}

/** A use as the service writes it: without `app`, `name` is what the program calls itself. */
export interface FakeUse {
  readonly word: string;
  readonly state: "open" | "waiting" | "refused";
  readonly app?: string;
  readonly name: string;
  readonly since: number;
}

/** A stand-in for the service of the questions (`com.rougeos.Permissions`): one follower, and an answer
 *  or a close counts only after `Shown`. */
export async function startFakePermissions(): Promise<FakePermissions> {
  let standing: FakeQuestion | undefined;
  let shown: string | undefined;
  let follower: FakeCall | undefined;
  let isRefused = false;
  let count = 0;
  const said: FakePermissions["said"][number][] = [];
  let uses: readonly FakeUse[] | undefined = [];
  const listeners = new Set<FakeCall>();
  const record: FakePermissions["record"] = (now) => {
    uses = now;
    for (const listener of listeners) {
      if (uses === undefined) listener.close();
      else listener.progress({ uses });
    }
  };
  const tell = () => follower?.progress(standing ? { question: standing } : {});
  const take = (question: FakeQuestion | undefined) => {
    standing = question;
    shown = undefined;
    tell();
  };
  const fake = await startFakeService({ interface: "com.rougeos.Permissions", socket: { perPerson: PERMISSIONS_SOCKET } }, (call) => {
    if (call.method === "Uses" && call.isFollowed) {
      if (uses === undefined) return call.close();
      listeners.add(call);
      void call.left.then(() => listeners.delete(call));
      return call.progress({ uses });
    }
    if (call.method === "Watch" && call.isFollowed) {
      follower?.close();
      follower = call;
      shown = undefined;
      void call.left.then(() => {
        if (follower === call) follower = undefined;
      });
      return tell();
    }
    const { number, answers } = call.parameters as { number?: string; answers?: { word: string; yes: boolean }[] };
    const isStanding = standing !== undefined && standing.number === number && follower !== undefined;
    if (call.method === "Shown") {
      if (!isStanding) return call.fail("Gone");
      shown = number;
      return call.answer({});
    }
    if (call.method !== "Answer" && call.method !== "Close") return call.fail("BadRequest");
    if (!isStanding || shown !== number) return call.fail("Gone");
    if (call.method === "Close") {
      said.push({ number: number!, isClosed: true });
    } else {
      if (!answers || answers.some(({ word }) => !standing!.permissions.some((one) => one.word === word))) return call.fail("BadRequest");
      if (isRefused) return call.fail("Failed");
      said.push({ number: number!, answers });
    }
    call.answer({});
    take(undefined);
  });
  return {
    questions: permissionQuestionsAt({ path: join(fake.folder, PERMISSIONS_SOCKET) }),
    uses: deviceUsesAt({ path: join(fake.folder, PERMISSIONS_SOCKET) }),
    record,
    folder: fake.folder,
    ask: (question) => {
      const number = String(++count);
      take({
        number, kind: "first", id: "org.example.App", name: "App", name_from: "source", source: "Flathub", maker: "confirmed",
        risks: [], running: false, permissions: [{ word: "files", on: true }], ...question,
      });
      return number;
    },
    standing: () => standing,
    takeBack: () => take(undefined),
    shown: () => shown,
    said,
    refuse: (value) => {
      isRefused = value;
    },
    followers: () => (follower ? 1 : 0),
    calls: fake.calls,
    stop: fake.stop,
  };
}

const HOUR = 3_600_000;

/** What `power.battery` holds, for the fake controller of a canvas entry. */
export const fakeBattery: Battery = {
  isPresent: true, percentage: 57, state: "discharging", timeToEmpty: 5400, timeToFull: undefined, health: 91, chargeCycles: 212, warning: "none",
};

/** What `power.history` holds: a day that ends at `now`, with a night on the charger and a gap where
 *  the computer was off. */
export function fakeBatteryHistory(now: number): BatteryHistory {
  const point = (hoursAgo: number, level: number, state: "charging" | "discharging", isAfterGap = false) =>
    ({ at: now - hoursAgo * HOUR, level, state, isAfterGap });
  return {
    isPresent: true,
    points: [
      point(23, 34, "charging"), point(21, 88, "charging"), point(20, 100, "charging"), point(16, 92, "discharging"),
      point(13, 71, "discharging"), point(6, 69, "discharging", true), point(3, 62, "discharging"), point(0.2, 57, "discharging"),
    ],
  };
}

/** What `power.chargeLimit` holds where the computer has one. */
export const fakeChargeLimit: ChargeLimit = { isPresent: true, isOn: false, start: 75, end: 80 };

/** What `power.sleeps` holds: one slept on the battery, one on the charger, and one that never came
 *  back, the newest last, all before `now`. */
export function fakeSleeps(now: number): readonly SleepRecord[] {
  return [
    { from: now - 40 * HOUR, to: undefined, end: "lost", levelBefore: 8, levelAfter: undefined, isOnMainsBefore: false, isOnMainsAfter: undefined },
    { from: now - 22 * HOUR, to: now - 16 * HOUR, end: "woke", levelBefore: 88, levelAfter: 92, isOnMainsBefore: true, isOnMainsAfter: true },
    { from: now - 12 * HOUR, to: now - 7 * HOUR, end: "woke", levelBefore: 71, levelAfter: 69, isOnMainsBefore: false, isOnMainsAfter: false },
  ];
}

/** One answer of each of the four, as the app gets them; what is left out is a value with a battery,
 *  its limit off. */
export interface FakeBatteryStart {
  readonly battery?: SystemValue<Battery>;
  readonly history?: SystemValue<BatteryHistory>;
  readonly chargeLimit?: SystemValue<ChargeLimit>;
  readonly sleeps?: SystemValue<readonly SleepRecord[]>;
  /** How a write of the limit ends; with no limit to write it ends `unavailable`. */
  readonly result?: "done" | "refused" | "unavailable" | "unknown";
}

export interface FakeBattery {
  /** The writes of the limit that came, in order. */
  readonly writes: () => readonly { readonly isOn: boolean }[];
  /** From now on; what is left out stays. */
  readonly set: (changes: FakeBatteryStart) => Promise<void>;
  readonly stop: () => Promise<void>;
}

const sleepLine = ({ from, to, end, levelBefore, levelAfter, isOnMainsBefore, isOnMainsAfter }: SleepRecord) => {
  const mains = (is: boolean | undefined) => (is === undefined ? "" : is ? "1" : "0");
  return `v=1 from=${Math.floor(from / 1000)} to=${to === undefined ? "" : Math.floor(to / 1000)} end=${end} `
    + `level=${levelBefore ?? ""},${levelAfter ?? ""} mains=${mains(isOnMainsBefore)},${mains(isOnMainsAfter)}\n`;
};

/** A stand-in for the battery, its history, its charge limit and the sleeps: the app's own code reads
 *  and writes the `power` sources as ever. Start it before the first watch of one of them, and end every
 *  watch before the next. It sets KIT_SYSTEM_HELPER, so no other helper family starts while it stands. */
export async function startFakeBattery(start: FakeBatteryStart = {}): Promise<FakeBattery> {
  const folder = await mkdtemp(join(tmpdir(), "kit-battery-"));
  const plan = join(folder, "plan.json");
  const sleeps = join(folder, "sleep", "history");
  const now = Date.now();
  // The plan holds each value as the helper says it.
  const helperHistory = (history: SystemValue<BatteryHistory>) => history.kind !== "value" ? history : {
    kind: "value",
    value: {
      isPresent: history.value.isPresent,
      points: history.value.points.map((p) => [p.at / 1000, p.level, p.state ?? null, p.isAfterGap ? 1 : 0]),
    },
  };
  const put = async (changes: FakeBatteryStart) => {
    let had: Record<string, unknown> = {};
    try {
      had = JSON.parse(await readFile(plan, "utf8"));
    } catch {}
    const { battery, history, chargeLimit, result } = changes;
    await writeFile(`${plan}.new`, JSON.stringify({
      ...had,
      ...(battery && { battery }),
      ...(history && { history: helperHistory(history) }),
      ...(chargeLimit && { chargeLimit }),
      ...(result && { result }),
    }));
    await rename(`${plan}.new`, plan);
    const said = changes.sleeps;
    if (said === undefined) return;
    if (said.kind === "noService") return rm(dirname(sleeps), { recursive: true, force: true });
    await mkdir(dirname(sleeps), { recursive: true });
    // A folder where the file belongs cannot be read: `unknown`.
    await rm(sleeps, { recursive: true, force: true });
    if (said.kind === "unknown") return void (await mkdir(sleeps));
    if (said.value.length === 0) return;
    await writeFile(`${sleeps}.new`, said.value.map(sleepLine).join(""));
    await rename(`${sleeps}.new`, sleeps);
  };
  await put({
    battery: { kind: "value", value: fakeBattery },
    history: { kind: "value", value: fakeBatteryHistory(now) },
    chargeLimit: { kind: "value", value: fakeChargeLimit },
    sleeps: { kind: "value", value: fakeSleeps(now) },
    result: "done",
    ...start,
  });
  const before = [process.env.KIT_SYSTEM_HELPER, process.env.KIT_FAKE_BATTERY_PLAN] as const;
  const record = sleepRecord.file;
  process.env.KIT_SYSTEM_HELPER = fileURLToPath(new URL("./fakeBatteryHelper.mjs", import.meta.url));
  process.env.KIT_FAKE_BATTERY_PLAN = plan;
  sleepRecord.file = sleeps;
  return {
    writes: () => {
      let text = "";
      try {
        text = readFileSync(`${plan}.writes`, "utf8");
      } catch {}
      return text.split("\n").filter((line) => line !== "").map((line) => JSON.parse(line));
    },
    set: put,
    stop: async () => {
      sleepRecord.file = record;
      for (const [name, value] of [["KIT_SYSTEM_HELPER", before[0]], ["KIT_FAKE_BATTERY_PLAN", before[1]]] as const) {
        if (value === undefined) delete process.env[name];
        else process.env[name] = value;
      }
      await rm(folder, { recursive: true, force: true });
    },
  };
}
