// The compositor's feed to the desktop's one program (desktop/apps/shell), read once for the process:
// what the parts' controllers watch outside the tree (kit/docs/app-structure.md). The menu bar's are
// useFocusedApp and useBarCenter.
//
// The compositor hands the pieces that ask for it (`readsShellFeed` in the program's declaration,
// `feed = yes` in its piece file) a descriptor of their own: the read end of a socket, with
// nothing on disk, so that no other process can read it. kit-react takes it, makes it
// close-on-exec and gives the program its number through `shellFeed()` (kit/docs/shell-surfaces.md,
// "The compositor's feed"). It carries JSON lines: `{"feed":1}` first (the feed's version), then
// the current state at once and one line at each change:
//
// - `{"focus":{"app_id":"com.rougeos.Tasks","title":"Tasks"}}` or `{"focus":null}` (T431). The line
//   names the focused toplevel window, never a surface of the shell; a popup changes nothing; a
//   dialog is a window of its own and is named with its own app id. A slow reader is not
//   blocked: only the latest state waits for it.
// - For the piece that takes the system keys (`takesSystemKeys`, `keys = system`; T555), the
//   state line also says `"capsLock"` (true while Caps Lock is on), and each system key pressed
//   is a line of its own, `{"key":"volumeUp","repeat":false}`: an event, not a state, so every one
//   comes, in order. A held level repeats (`"repeat":true`), from the compositor. Read here are
//   Caps Lock, the volume's three keys and the four of the lights (T1262), and the three media keys
//   (T555); the other keys change nothing until their levels come (kit/docs/proposals/bar-center-piece.md).
//   While the screen is locked the state line says `"levels":true` too, and the program says what a key
//   made of a level, `{"level":"volume","at":4375,"muted":false}`, for the locked screen's pill (T2219).
// - For the piece that has the launcher (`launcherSurface`, `launcher = …`; T972), the state line
//   also says `"launcher":"closed"` or `"opened"`, from the first on: the compositor keeps its panel
//   off the screen until its key. `"launcherOpenings":3` beside it is how often it was on the screen:
//   one that came and went between two lines is told from that. `{"launcher":"wanted"}` is a line of
//   its own, when the key found no panel ready. The program can say
//   `{"launcher":"open","opening":3}` (`askForLauncher`), and only once it has read `"closed"`; and
//   to a compositor whose line has `"launcherOnPress":true`, `{"launcher":"open"}` (`openLauncher`).
//   `"launcherView":"apps"` or `"shortcuts"` is what the panel is to show (T741): it changes before the
//   panel is shown, and while it is. The program says `{"launcher":"open","view":"shortcuts"}` for a
//   press on the panel's button for the other (`goToLauncherView`). `"launcherViews":4` beside it is new at
//   each change, and the program says `{"launcher":"drawn","n":4}` once its picture of that is with the
//   compositor (`sayLauncherDrawn`), which shows the panel then.
// - For the piece that is told how each app is (`readsAppStates`, `apps = yes`; T662), the state line
//   also has `"apps"` and `"programs"`, and the focus names one of them (desktop/compositor/README.md,
//   "How each app is"). It can say two things back: ask them whether they answer (`askApps`), and end
//   a program that is no app (`endProgram`). A part reads them joined with how their starts went:
//   @rouge-kit/shell-app-states.
//
// - For the piece that starts the last session's apps again (`restoresApps`, T426), the state line
//   also says `"restore":{"start":["org.example.Mail"],"offer":[],…}`: the apps to start now, in that
//   order, and those that did not come back by themselves and are offered to the person. Each of the
//   first stays there until the program says `{"restore":"started","id":"…"}` or `"failed"`; the offer
//   until it says `{"restore":"open"}` or `"dismiss"`, 7 days at most. It says the person's setting as
//   `{"restore":"setting","on":true}`, and their answer for one end as `{"restore":"end","on":false}`.
//
// - For the piece that has the column (`area`, T1731), the state line also says
//   `"area":{"end":392,"backs":2}`: how far the desktop's end edge is in, and how many asks are over.
//   `"why"` says what gave the edge back. The program says `{"area":"in","end":392}`,
//   `{"area":"back"}` and, for all that the compositor moves, `{"motion":"reduced"}` or `"full"`. A
//   compositor that says no `area` cannot do any of it, and is told nothing. Its state line also
//   says `"locked"`: whether the screen is locked (T1781). `"wakes":2` (T1866) is how often the
//   computer woke: a timer here stands still while it sleeps, so what shows the time of day looks again
//   at each (`watchWakes`). The first count read is where the program starts from. And
//   `"desktops":{"all":[1,3],"inSight":3}` (T629): the desktops of the bar's screen, from left to
//   right, by numbers that are never used again. The program says `{"desktop":3}` to go to one.
//   For a person who types in several ways (T1922) there is
//   `"typing":{"methods":[{"layout":"us","name":"English (US)"},{"typing":"korean"}],"on":1,"plain":null}`,
//   and the program says `{"method":{"typing":"korean"}}` for one of them. (A layout more, T2485:
//   `{"layout":"ch","variant":"fr","name":"French (Switzerland)"}`, by the first two.) `plain` says why the keys type
//   plain letters all the same: `"app"`, the one in front takes no text, or `"field"`, which may want a password.
// - For the piece that draws the system's questions (`questions`, T1734), the state line also says
//   `"question":{"mayShow":true,"hidden":0}`: false while no question may be seen (the lock), and
//   `hidden` counts how often that began, so that one that was over before the line came is heard
//   of too. With one up it also has `"up":"7"` and `"asked"`: whether the person's own press started the app. The program
//   says `{"question":"up","number":"7","app":"…","token":"…"}`, then `"answered"` or `"down"`,
//   and `"move"` at a press on an empty part of the card. `"stuck":{"n":3,"id":"org.example.Mail"}`, or
//   `"program":7` in place of the id, is the person's click in a window of an app that does not answer
//   (T2857), the app named as in `apps` and `programs`; it goes when the app answers or its window goes.
//   The program says `{"question":"stuck","number":"stuck-3","of":3}` for the message of it, and
//   `"closed"` once the person has answered.
//
// - For the piece that asks what to end when memory runs out (`memory`, T2487), the state line also
//   says `"memory":{"enough":true,"units":[…]}` while everything is paused, whole at each change, and
//   `{"locked":true}` alone while the screen is locked. The program says
//   `{"memory":"end","ids":["4711"]}` or `{"memory":"goOn"}`, each for one press of the person's; one
//   that is not taken is answered with `{"memory":"refused"}`. Where the key has an `"n":7`, the program
//   says `{"memory":"drawn","n":7}` once its picture of that is with the compositor, which ends a program
//   that does not. The lines are written down in desktop/compositor/docs/memory-line.md.
// - For the piece that shows notifications as they come (`bannerSurface`, `banners = …`; T2431), a line of
//   its own each time the key that goes to what waits is pressed, Control-Command-N:
//   `{"waiting":"question"}` or `"banner"`, whose surface has the keyboard then, or `"nothing"`.
//
// - For the piece that takes the system keys, the state line also says `"reader":false` or `true`: whether
//   the screen reader is on (T2603). The program says `{"reader":"on"}` or `{"reader":"off"}`. A
//   compositor that says no `reader` cannot turn it on.
//
// - For the piece with `awake = yes` (`showsAwakeApps`; T868), the state line also says
//   `"awake":[{"id":"org.example.Video","stopped":false}]`, the apps that keep the screen on or would
//   if they were not stopped, and `"awakeUntil"` while the person's own hour runs, in milliseconds
//   since 1970. The program says `{"awake":"stop","id":"…"}`, `{"awake":"allow","id":"…"}` and
//   `{"awake":"hold","seconds":3600}` (0 ends the hour), and shows only what comes back. A compositor
//   that says no `awake` is told nothing.
//   While an app runs that has game mode, or had it (T1961), there is also
//   `"game":{"id":"org.example.Chess","on":true,"stopped":false}`: whether it is on now, and whether the
//   person has turned it off for that app, which holds until it quits. The program says
//   `{"game":"stop","id":"…"}` or `{"game":"allow","id":"…"}`.
//
// - For the piece that has the row of apps (`switcherSurface`, `switcher = …`; T2208), the state
//   line says `"switcher":null`, or while an app is chosen with the keys
//   `{"n":7,"at":1,"apps":[{"id":"…","stuck":false,"asks":false}]}`. The program says
//   `{"switcher":"drawn","n":7}` once its picture of that is with the compositor, and
//   `{"switcher":"choose","n":7,"at":2}` for a press on an app.
//
// - For the piece that has the list of words (`wordsSurface`, `words = …`; T1922), the state line
//   says `"words":null`, or while a typing method offers some
//   `{"n":7,"rows":["…"],"marked":0,"before":false,"after":true}`, with `"text"` in an app that does not
//   say where its caret is. The program says `{"words":"drawn","n":7}` once its picture of that is with
//   the compositor, and `{"words":"choose","n":7,"at":2}` for a press on a word. **It is what the person
//   is typing: no line of a log here has it.**
//
// - For the piece that shows the dock (`dockSurface`, `dock = …`; T2390), the state line also says
//   `"windows":[{"window":12,"id":"…","title":"…","front":true}]` (`program` in place of `id` for what is no
//   app): the person's windows on every desktop, the one used last first, dialogs left out, 64 at most. The program
//   says `{"bring":12}` for a press of the person's: that window comes forward. And `{"move":12}`: it comes
//   forward and the pointer moves it, until the person puts it down (T2456). What a window is
//   called is private: no line of a log here has it. One that is full screen has `"fullscreen":true`, the one
//   that is moved so now `"moving":true`. One that is minimized has `"minimized":true`, and
//   `"picture":[48,30]` where the compositor has a small picture of it, in pixels: the size alone (T2393). It says `{"dock":"look"}` too, as an app that could
//   not open gets its mark: a dock that hides is shown for a few seconds. While Control-F3 has the keyboard
//   on the dock the line says `"dockKeys":2`, how often it brought it, and the program says
//   `{"dock":"leave"}` as it opens something. It says `{"starts":7}` at a press that starts or opens something
//   and `{"unopened":7}` if nothing comes of it (`sayStarting`, T2848). The piece that has the launcher says `{"toDock":true}` for a
//   press on the dock's row in the list of shortcuts (T2613).
//
// - For the piece that shows the apps' menus (`showsAppMenus`, `app_menus = yes`; T741), the focus also says
//   which window it is, whose, and where its menus are: `"window":12,"isOnly":true,"client":{…},"menus":{…}`.
//   That goes to the program that reads them (@rouge-kit/shell-app-menus), as it is. The program says
//   `{"app_menu":"press","window":12,"n":5}` for an item that the person chose, and is answered on a line of its
//   own, `{"app_menu":"now","n":5}` or `"refused"`: only after `now` may the item go to the app. With `keys` (a row
//   of a declared menu, T2542) the compositor presses them in the window, and `now` says that it has.
//
// - For the piece that may order an end (`ordersSessionEnd`, `ends = yes`; T933), the state line
//   also says `"canEnd":true`, and while an order stands `"ending":{"left":[{"id":"…","answers":true}]}`
//   (`program` for what is no app's): what is still open of what was asked to close. The program
//   says `{"end":"begins"}` with a press of the person's, `{"end":"later"}` to keep that press for a
//   `begins` that comes once work has finished, and `{"end":"back"}`. `{"end":"refused"}` is a line
//   of its own: the order was not taken.
//
// A field not known here is ignored, never an error: later versions add to the lines.
//
// The app id of a sandboxed app is its sandbox's (T2065). What else the feed says of a window (its
// title, and the app id of a program in no sandbox) is that window's claim, set by its client: shown,
// never trusted (shell-menubar/src/appMenus.tsx). An empty app id is no app, and nothing is shown: a window mapped
// again has it until its client sets one, and an app whose sandbox gave none has it for good.
//
// Without a feed (the canvas, macOS, a process the compositor did not start), there is no focused
// window, no Caps Lock and no key. A feed of another version is said once and not
// read.
//
// Threads: the descriptor is the process's, and the app's code runs in a worker thread
// (packages/cli/node/launch.mjs), which shares the process's descriptors. It is opened once, at
// its first use, as a socket on the worker's own event loop (non-blocking: no thread of Node's
// pool waits on it), and kept for the life of the process. Nothing else is opened or closed.
import { writeSync } from "node:fs";
import { Socket } from "node:net";
import { log, shellFeed } from "@rouge-kit/react/platform";

//
// Types.
//

/** A system key the desktop acts on, by its name on the feed. */
export type SystemKey = "volumeUp" | "volumeDown" | "mute" | "brightnessUp" | "brightnessDown" | "keyboardLightUp" | "keyboardLightDown" | "play" | "next" | "previous";

/** How a level that a system key changes stands: 0 to 1. */
export interface SystemLevel {
  readonly kind: "volume" | "brightness" | "keyboard";
  readonly level: number;
  readonly isMuted: boolean;
}

/** What the compositor says of the system's question: whether one may be seen, the number of the one
 *  that is up, and whether the person's own press asked for it. */
export interface QuestionFeed {
  readonly mayShow: boolean;
  /** How often it has happened that none could be shown. */
  readonly hidden: number;
  readonly up: string | undefined;
  readonly isAsked: boolean;
  /** The person's click in a window of an app that does not answer, the oldest that is not answered. */
  readonly stuck?: StuckPress | undefined;
  /** Its word on the last press it was asked about, by the piece's number for it. */
  readonly judged?: { readonly press: number; readonly counts: boolean };
}

/** A click in a window that does not answer: its number, and the app's id or else the program's number.
 *  `start`: the start of the app's copy that the window is of (`AppRun.start`); undefined where the
 *  compositor cannot tell the copy. */
export interface StuckPress {
  readonly number: number;
  readonly appId: string | undefined;
  readonly program: number | undefined;
  readonly start: string | undefined;
}

/** One thing that is paused: a unit of the person's service manager. An app can have several. */
export interface PausedUnit {
  readonly id: string;
  /** The app's id; undefined where the unit names none. */
  readonly app: string | undefined;
  /** The unit's own name. */
  readonly name: string;
  readonly isContainer: boolean;
  readonly windowCount: number;
  readonly bytes: number;
  /** It was told to end, and is not gone yet. */
  readonly isEnding: boolean;
}

/** Memory ran out and everything is paused: what the compositor says of it. */
export interface PausedMemory {
  /** The person's own, the largest first. */
  readonly units: readonly PausedUnit[];
  /** What other people's take together; 0 where they have none. */
  readonly otherBytes: number;
  /** False: pausing frees no more, and only ending one helps. */
  readonly isEnough: boolean;
  /** Of this state, for `sayMemoryDrawn`; undefined from a compositor that does not ask for that. */
  readonly number?: number;
}

/** What the piece that draws the questions says of one. The token is a secret, never logged. */
export type QuestionLine =
  | { readonly question: "up"; readonly number: string; readonly app: string; readonly token: string | undefined }
  /** A button was pressed: does the person's press count? `press` is the piece's own number for it. */
  | { readonly question: "answered"; readonly number: string; readonly press: number }
  /** The person pressed an empty part of the card: the compositor moves it while they hold. */
  | { readonly question: "move"; readonly number: string }
  /** The message for the click `of` stands; and the person has answered it. */
  | { readonly question: "stuck"; readonly number: string; readonly of: number }
  | { readonly question: "closed"; readonly number: string }
  /** `saved`: the person's yes is kept, and the app opens. */
  | { readonly question: "down"; readonly number: string; readonly saved?: true };

/** Where the key that goes to what waits led: the surface has the keyboard, or nothing waits. */
export type WaitingPlace = "question" | "banner" | "nothing";

/** How the launcher's panel stands: on the screen or off it. */
export type LauncherState = "opened" | "closed";

/** What the launcher's panel shows: the apps, or the list of shortcuts. */
export type LauncherView = "apps" | "shortcuts";

/** What the launcher's panel is to show, and the number of it: another at each change. */
export interface ToldLauncherView {
  readonly view: LauncherView;
  readonly number: number;
}

/** An app that keeps the screen on, or would if the person had not stopped it. */
export interface AwakeApp {
  readonly id: string;
  readonly isStopped: boolean;
}

/** What keeps the screen on. */
export interface Awake {
  readonly apps: readonly AwakeApp[];
  /** When the person's own hour ends, in milliseconds since 1970; undefined while none runs. */
  readonly until: number | undefined;
}

/** The game that has game mode, or had it last and runs still. */
export interface GameMode {
  readonly id: string;
  readonly isOn: boolean;
  /** The person has turned it off for this app. */
  readonly isStopped: boolean;
}

/** An app, or a program that is none, with a window still open before an end. */
export interface EndingApp {
  /** Its app's id; undefined for a program that is no app. */
  readonly id: string | undefined;
  readonly isResponding: boolean;
}

/** Whether an end's closing can be ordered, and what is left while an order stands. */
export interface Ending {
  readonly canEnd: boolean;
  readonly left: readonly EndingApp[] | undefined;
}

/** The desktop's end edge: how far in it is (0: not), how many asks for it are over, and what gave
 *  it back where the program did not (`asked` where it did). */
export interface DesktopArea {
  readonly end: number;
  readonly backs: number;
  readonly why: string | undefined;
}

/** The desktops of the bar's screen, from left to right, each by its number, and the one shown. */
export interface DesktopRow {
  readonly all: readonly number[];
  readonly inSight: number;
}

/** One of the ways the person types, as the compositor says it and as it is asked for. */
export type TypingMethod =
  /** A layout, the account's own the first: its code ("ch"), its variant ("fr") if it is one, and what the
   *  keyboard's data calls it, in English ("French (Switzerland)"). */
  | { readonly layout: string; readonly variant?: string; readonly name: string }
  /** One that makes other letters of the keys: "korean". */
  | { readonly typing: string };

/** The ways the person types, for one who has several. */
export interface TypingState {
  readonly methods: readonly TypingMethod[];
  /** The place in `methods` of the one that is on. */
  readonly on: number;
  /** Why the keys type plain letters all the same: the app in front takes no text, or its field may
   *  want a password. */
  readonly plain: "app" | "field" | undefined;
}

/** The choice of an app that is being made with the keys. */
export interface SwitcherState {
  /** Which state of it: what is said back names it. */
  readonly number: number;
  readonly selected: number;
  readonly apps: readonly { readonly id: string; readonly isStuck: boolean; readonly isAsking: boolean }[];
}

/** The words that a typing method offers for what the person is typing: private, as that is. */
export interface WordsState {
  /** Which state of them: what is said back names it. */
  readonly number: number;
  /** A page of them, nine at most. The person's key for each is its place, from 1. */
  readonly rows: readonly string[];
  /** The place of the one that Space takes. */
  readonly marked: number | undefined;
  readonly hasBefore: boolean;
  readonly hasAfter: boolean;
  /** What is typed so far, where the app may not show it. */
  readonly text: string | undefined;
}

/** What became of it, or that its key found none ready. */
export type LauncherEvent = LauncherState | "wanted";

export interface FocusedApp {
  /** The app's id: its sandbox's, or what the window of a program in no sandbox says
   *  (ours are reverse-DNS: `com.rougeos.Tasks`). */
  readonly appId: string;
  /** The window's title; empty when it has none. */
  readonly title: string;
}

/** The window in front, for the program that reads its menus (desktop/system/menus). */
export interface FrontWindow {
  /** As `FocusedApp.appId`, and a claim as much. Empty for no app. */
  readonly appId: string;
  /** The compositor's number for it, never given to another. */
  readonly window: number;
  /** Its program has no other main window. */
  readonly isOnly: boolean;
  /** It is a dialog of its app: no shortcut of a declared menu is pressed in it. */
  readonly isDialog: boolean;
  /** It is in front over the whole of the bar's screen: the bar has the button to leave, and its key opens the
   *  app's menus, not the system's. */
  readonly isFullScreen: boolean;
  /** The keys of such shortcuts that none of the person's layouts gives. */
  readonly noKeys: unknown;
  /** Whose window it is, and where it says that its menus are, in the compositor's words. Undefined: it has none. */
  readonly client: unknown;
  readonly menus: unknown;
}

/** Who a program is to the compositor: an app by the id of the unit it runs in, or a program by itself
 *  by a number of the compositor's, never given again. */
export type AppKey = { readonly id: string } | { readonly program: number };

/** An app that has a connection to the compositor, or is opening. */
export interface ToldApp {
  readonly id: string;
  readonly windows: number;
  readonly answers: boolean;
  /** Since when, in milliseconds of the machine's steady clock; `isLate`: a window of it waits, 10 s on. */
  readonly opening: { readonly since: number; readonly isLate: boolean } | undefined;
  /** When the last of its windows was made that has not shown yet, on the same clock. Not among `windows`. */
  readonly waitingSince: number | undefined;
  /** Of an entry of a package that has several (LibreOffice Calc), whose windows are shown under it: the
   *  package's id. Those windows are counted in the package's own row too. */
  readonly of?: string | undefined;
  /** Of a package with windows shown under its entries: how many are its own. Its icon goes by these. */
  readonly ownWindows?: number | undefined;
}

/** A program with a window that is no app the system knows. */
export interface ToldProgram {
  readonly program: number;
  /** What its window in front says of itself: to be shown, never trusted. */
  readonly claimed: FocusedApp;
  readonly windows: number;
  readonly answers: boolean;
}

/** What the person started at the locked screen, for this program to do; `back`: it is taken back, as they
 *  came in or went. */
export type LeaveOrder = "sleep" | "restart" | "shutDown" | "back";

/** Why such an order came to nothing: an app has work under way or a window did not close; others are
 *  signed in; anything else. No name goes with it, as anybody can read the locked screen. */
export type LeaveRefusal = "work" | "people" | "failed";

/** A saved network that the person presses on there, to be joined. */
export interface JoinOrder {
  readonly savedId: string;
  readonly number: number;
  /** Whether it is too late to begin it: the locked screen says by now, or soon, that it came to nothing. */
  readonly isLate: () => boolean;
}

/** What became of it. */
export type JoinEnd = "done" | "failed";

/** A window of the person's, on any desktop. */
export interface ToldWindow {
  /** The compositor's number for it, never given to another. */
  readonly window: number;
  readonly app: AppKey;
  /** What it calls itself: private, so never logged. Empty when it says nothing. */
  readonly title: string;
  /** It has the keyboard, or a dialog of its has. */
  readonly isInFront: boolean;
  /** It is in the dock, and not on its desktop. */
  readonly isMinimized: boolean;
  readonly isFullscreen: boolean;
  /** The pointer and the arrow keys move it now (`moveWindow`). */
  readonly isMoving: boolean;
  /** It is on its way into the dock and still far from its place there: the dock draws no icon for it. */
  readonly isComing: boolean;
  /** Of a minimized one: the width and height, in pixels, of the small picture that the compositor has of
   *  it and draws where the dock says (`WindowPicturePlace`, T2393). None: it has none. */
  readonly picture: readonly [number, number] | undefined;
}

/** How each app is, all of it at each change. */
export interface ToldApps {
  readonly apps: readonly ToldApp[];
  readonly programs: readonly ToldProgram[];
  /** Whose window has the keyboard. */
  readonly focus: AppKey | undefined;
}

//
// Constants.
//

/** The version of the feed that is read here. */
const FEED_VERSION = 1;

/** The keys the desktop acts on; a key line naming another is skipped. */
const SYSTEM_KEYS: ReadonlySet<string> = new Set<SystemKey>(["volumeUp", "volumeDown", "mute", "brightnessUp", "brightnessDown", "keyboardLightUp", "keyboardLightDown", "play", "next", "previous"]);

const LEAVE_ORDERS = ["sleep", "restart", "shutDown", "back"] as const satisfies readonly LeaveOrder[];

/** More characters than this without a line end are no line of the feed: they are dropped, and that is
 *  said. Counted as a string here has them, where one of the longest titles is twice its characters. The
 *  longest state line has 203 thousand, with 64 windows, 65 programs, 32 apps that ask for attention and
 *  128 apps that run beside them; and while memory has run out, 1200 more for each of 512 units at the
 *  most. */
const MOST_PENDING = 1024 * 1024;

/** The longest line that the compositor takes, in bytes and without its end. At a longer one it hears
 *  no more of the program. */
const MOST_SAID = 512;

//
// The feed, read once for the process.
//

const focusListeners = new Set<(app: FocusedApp | undefined) => void>();
const capsLockListeners = new Set<(isOn: boolean | undefined) => void>();
const keyListeners = new Set<(key: SystemKey, isRepeat: boolean) => void>();
const waitingListeners = new Set<(place: WaitingPlace) => void>();
const launcherListeners = new Set<(event: LauncherEvent) => void>();
const launcherViewListeners = new Set<(told: ToldLauncherView) => void>();
const areaListeners = new Set<(area: DesktopArea | undefined) => void>();
const restoreListeners = new Set<(start: readonly string[]) => void>();
let appsToStart: readonly string[] = [];
const switcherListeners = new Set<(state: SwitcherState | undefined) => void>();
let switcher: SwitcherState | undefined;
const wordsListeners = new Set<(state: WordsState | undefined) => void>();
let words: WordsState | undefined;
const offerListeners = new Set<(offer: readonly string[]) => void>();
let appsOffered: readonly string[] = [];
const reopenListeners = new Set<(isOn: boolean) => void>();
/** The setting as the compositor has it; undefined while it has said nothing of apps that come back. */
let reopening: boolean | undefined;
let area: DesktopArea | undefined;
const desktopListeners = new Set<(row: DesktopRow | undefined) => void>();
let desktops: DesktopRow | undefined;
const typingListeners = new Set<(typing: TypingState | undefined) => void>();
let typing: TypingState | undefined;
const lockedListeners = new Set<(isLocked: boolean) => void>();
let locked: boolean | undefined;
const wakeListeners = new Set<() => void>();
let wakes: number | undefined;
const behindListeners = new Set<(isBehind: boolean) => void>();
let behind: boolean | undefined;
const canLockListeners = new Set<(canLock: boolean) => void>();
let canLock: boolean | undefined;
const readerListeners = new Set<(isReaderOn: boolean | undefined) => void>();
let isReaderOn: boolean | undefined;
let areLevelsWanted = false;
const dockKeysListeners = new Set<() => void>();
let dockKeys: number | undefined;
const awakeListeners = new Set<(awake: Awake | undefined) => void>();
let awake: Awake | undefined;
const gameListeners = new Set<(game: GameMode | undefined) => void>();
let game: GameMode | undefined;
const appsListeners = new Set<(told: ToldApps | undefined) => void>();
const questionListeners = new Set<(feed: QuestionFeed | undefined) => void>();
let question: QuestionFeed | undefined;
const memoryListeners = new Set<(paused: PausedMemory | undefined) => void>();
const memoryRefusedListeners = new Set<() => void>();
let pausedMemory: PausedMemory | undefined;
let focus: FocusedApp | undefined;
const endingListeners = new Set<(ending: Ending) => void>();
const endRefusedListeners = new Set<() => void>();
const quitListeners = new Set<(said: QuitSaid) => void>();
const leaveListeners = new Set<(order: LeaveOrder, number: number) => void>();
const joinListeners = new Set<(order: JoinOrder) => void>();
let ending: Ending = { canEnd: false, left: undefined };
let capsLock: boolean | undefined;
let launcher: LauncherState | undefined;
let launcherOpenings: number | undefined;
let opensLauncherOnPress = false;
let launcherView: ToldLauncherView | undefined;
let toldApps: ToldApps | undefined;
let toldAppsLine = "";
const frontListeners = new Set<(front: FrontWindow | undefined) => void>();
let front: FrontWindow | undefined;
/** The presses for a window that the compositor has not answered, by their numbers. */
const handOvers = new Map<number, (mayRun: boolean) => void>();
let lastHandOver = 0;
const windowsListeners = new Set<(windows: readonly ToldWindow[] | undefined) => void>();
let toldWindows: readonly ToldWindow[] | undefined;
let toldWindowsLine = "";
/** How many starts the dock has told of (`sayStarting`). */
let starts = 0;
let isOpened = false;

function publishFocus(app: FocusedApp | undefined): void {
  if (app?.appId === focus?.appId && app?.title === focus?.title) {
    return;
  }
  focus = app;
  focusListeners.forEach((listener) => listener(app));
}

function publishFront(next: FrontWindow | undefined): void {
  if (JSON.stringify(next) === JSON.stringify(front)) {
    return;
  }
  front = next;
  frontListeners.forEach((listener) => listener(next));
}

/** The window in front that a line names, for a piece that is told whose it is. */
function frontOf(value: unknown): FrontWindow | undefined {
  const { app_id: appId, window, isOnly, isDialog, isFullScreen, noKeys, client, menus } = (value ?? {}) as Record<string, unknown>;
  if (typeof window !== "number" || client === undefined) {
    return undefined;
  }
  return { appId: typeof appId === "string" ? appId : "", window, isOnly: isOnly === true, isDialog: isDialog === true, isFullScreen: isFullScreen === true, noKeys, client, menus };
}

function endHandOver(n: number, mayRun: boolean): void {
  handOvers.get(n)?.(mayRun);
  handOvers.delete(n);
}

function publishCapsLock(isOn: boolean | undefined): void {
  if (isOn === capsLock) {
    return;
  }
  capsLock = isOn;
  capsLockListeners.forEach((listener) => listener(isOn));
}

function publishLauncher(state: LauncherState, openings: number | undefined): void {
  const hasMissedOne = state === launcher && openings !== launcherOpenings;
  const events: readonly LauncherState[] = hasMissedOne ? [state === "opened" ? "closed" : "opened", state] : state === launcher ? [] : [state];
  launcher = state;
  launcherOpenings = openings;
  events.forEach((event) => launcherListeners.forEach((listener) => listener(event)));
}

function publishLauncherView(view: unknown, number: unknown): void {
  if ((view === "apps" || view === "shortcuts") && typeof number === "number" && number !== launcherView?.number) {
    const told: ToldLauncherView = { view, number };
    launcherView = told;
    launcherViewListeners.forEach((listener) => listener(told));
  }
}

const isSameList = (one: readonly string[], other: readonly string[]) => one.length === other.length && one.every((id, i) => id === other[i]);

function publishAppsToStart(start: readonly string[]): void {
  if (isSameList(start, appsToStart)) {
    return;
  }
  appsToStart = start;
  restoreListeners.forEach((listener) => listener(start));
}

function publishReopening(value: unknown): void {
  const on = value !== null && typeof value === "object" ? (value as Record<string, unknown>).on : undefined;
  if (typeof on !== "boolean" || on === reopening) {
    return;
  }
  reopening = on;
  reopenListeners.forEach((listener) => listener(on));
}

function publishQuestion(next: QuestionFeed | undefined): void {
  if (next?.mayShow === question?.mayShow && next?.hidden === question?.hidden && next?.up === question?.up && next?.isAsked === question?.isAsked && next?.judged?.press === question?.judged?.press && next?.stuck?.number === question?.stuck?.number && next?.stuck?.start === question?.stuck?.start) {
    return;
  }
  question = next;
  questionListeners.forEach((listener) => listener(next));
}

/** What a line says of the question, or undefined for one that says nothing of it. */
function questionOf(value: unknown): QuestionFeed | undefined {
  if (value === null || typeof value !== "object") {
    return undefined;
  }
  const { mayShow, hidden, up, asked, judged, stuck } = value as { mayShow?: unknown; hidden?: unknown; up?: unknown; asked?: unknown; judged?: unknown; stuck?: unknown };
  const { press, counts } = (judged !== null && typeof judged === "object" ? judged : {}) as { press?: unknown; counts?: unknown };
  return { mayShow: mayShow === true, hidden: typeof hidden === "number" ? hidden : 0, up: typeof up === "string" ? up : undefined, isAsked: asked === true,
    judged: typeof press === "number" ? { press, counts: counts === true } : undefined, stuck: stuckOf(stuck) };
}

function stuckOf(value: unknown): StuckPress | undefined {
  const { n, id, program, start } = (value !== null && typeof value === "object" ? value : {}) as { n?: unknown; id?: unknown; program?: unknown; start?: unknown };
  return typeof n === "number" && (typeof id === "string" || typeof program === "number")
    ? { number: n, appId: typeof id === "string" ? id : undefined, program: typeof program === "number" ? program : undefined, start: typeof start === "string" ? start : undefined }
    : undefined;
}

function publishMemory(next: PausedMemory | undefined): void {
  if (JSON.stringify(next) === JSON.stringify(pausedMemory)) {
    return;
  }
  pausedMemory = next;
  memoryListeners.forEach((listener) => listener(next));
}

/** What a state line says is paused: undefined while nothing is, and behind the lock. */
function pausedMemoryOf(value: unknown): PausedMemory | undefined {
  const { units, others, enough, n } = (value !== null && typeof value === "object" ? value : {}) as { units?: unknown; others?: unknown; enough?: unknown; n?: unknown };
  if (!Array.isArray(units)) {
    return undefined;
  }
  const own = units.flatMap((unit: unknown): PausedUnit[] => {
    const { id, app, name, kind, windows, bytes, ending } = (unit !== null && typeof unit === "object" ? unit : {}) as Readonly<Record<string, unknown>>;
    return typeof id === "string" && typeof name === "string"
      ? [{ id, app: typeof app === "string" ? app : undefined, name, isContainer: kind === "container", windowCount: typeof windows === "number" ? windows : 0, bytes: typeof bytes === "number" ? bytes : 0, isEnding: ending === true }]
      : [];
  });
  return { units: own, otherBytes: typeof others === "number" ? others : 0, isEnough: enough !== false, ...(typeof n === "number" && { number: n }) };
}

function publishAppsOffered(offer: readonly string[]): void {
  if (isSameList(offer, appsOffered)) {
    return;
  }
  appsOffered = offer;
  offerListeners.forEach((listener) => listener(offer));
}

function publishEnding(next: Ending): void {
  if (JSON.stringify(next) === JSON.stringify(ending)) {
    return;
  }
  ending = next;
  endingListeners.forEach((listener) => listener(next));
}

/** What a state line says of an end. */
function endingOf(canEnd: unknown, value: unknown): Ending {
  const left = value !== null && typeof value === "object" ? (value as { left?: unknown }).left : undefined;
  return {
    canEnd: canEnd === true,
    left: Array.isArray(left)
      ? left.flatMap((app: unknown) => {
          const { id, program, answers } = (app !== null && typeof app === "object" ? app : {}) as { id?: unknown; program?: unknown; answers?: unknown };
          return typeof id === "string" || typeof program === "number" ? [{ id: typeof id === "string" ? id : undefined, isResponding: answers !== false }] : [];
        })
      : undefined,
  };
}

function publishCanLock(value: boolean): void {
  if (value === canLock) {
    return;
  }
  canLock = value;
  canLockListeners.forEach((listener) => listener(value));
}

function publishReader(value: boolean | undefined): void {
  if (value === isReaderOn) {
    return;
  }
  isReaderOn = value;
  readerListeners.forEach((listener) => listener(value));
}

function publishDockKeys(times: number | undefined): void {
  if (times === dockKeys) {
    return;
  }
  dockKeys = times;
  dockKeysListeners.forEach((listener) => listener());
}

function publishLocked(isLocked: boolean): void {
  if (isLocked === locked) {
    return;
  }
  locked = isLocked;
  lockedListeners.forEach((listener) => listener(isLocked));
}

/** The first count is where this program starts from, and no wake. */
function publishWakes(count: number): void {
  const isWake = wakes !== undefined && count !== wakes;
  wakes = count;
  if (isWake) {
    wakeListeners.forEach((listener) => listener());
  }
}

function publishBehind(isBehind: boolean): void {
  if (isBehind === behind) {
    return;
  }
  behind = isBehind;
  behindListeners.forEach((listener) => listener(isBehind));
}

function publishArea(next: DesktopArea | undefined): void {
  if (next?.end === area?.end && next?.backs === area?.backs && next?.why === area?.why) {
    return;
  }
  area = next;
  areaListeners.forEach((listener) => listener(next));
}

function publishDesktops(next: DesktopRow | undefined): void {
  if (next?.inSight === desktops?.inSight && next?.all.join() === desktops?.all.join()) {
    return;
  }
  desktops = next;
  desktopListeners.forEach((listener) => listener(next));
}

function publishTyping(next: TypingState | undefined): void {
  if (JSON.stringify(next) === JSON.stringify(typing)) {
    return;
  }
  typing = next;
  typingListeners.forEach((listener) => listener(next));
}

/** The ways of typing that a line names, or undefined for one that names none or is not understood. */
function typingOf(value: unknown): TypingState | undefined {
  const { methods, on, plain } = (value !== null && typeof value === "object" ? value : {}) as { methods?: unknown; on?: unknown; plain?: unknown };
  const isMethod = (method: unknown): method is TypingMethod => {
    const { layout, variant = "", name, typing: its } = (method !== null && typeof method === "object" ? method : {}) as { layout?: unknown; variant?: unknown; name?: unknown; typing?: unknown };
    return typeof its === "string" || (typeof layout === "string" && typeof variant === "string" && typeof name === "string");
  };
  if (!Array.isArray(methods) || !methods.every(isMethod) || typeof on !== "number" || methods[on] === undefined) {
    return undefined;
  }
  return { methods, on, plain: plain === "app" || plain === "field" ? plain : undefined };
}

function publishSwitcher(next: SwitcherState | undefined): void {
  if (next?.number === switcher?.number) {
    return;
  }
  switcher = next;
  switcherListeners.forEach((listener) => listener(next));
}

/** The choice a line names, or undefined for one that names none or is not understood. */
function switcherOf(value: unknown): SwitcherState | undefined {
  const { n, at, apps } = (value !== null && typeof value === "object" ? value : {}) as { n?: unknown; at?: unknown; apps?: unknown };
  if (typeof n !== "number" || typeof at !== "number" || !Array.isArray(apps)) {
    return undefined;
  }
  return {
    number: n,
    selected: at,
    apps: apps.flatMap((app: unknown) => {
      const { id, stuck, asks } = (app !== null && typeof app === "object" ? app : {}) as { id?: unknown; stuck?: unknown; asks?: unknown };
      return typeof id === "string" ? [{ id, isStuck: stuck === true, isAsking: asks === true }] : [];
    }),
  };
}

function publishWords(next: WordsState | undefined): void {
  if (next?.number === words?.number) {
    return;
  }
  words = next;
  wordsListeners.forEach((listener) => listener(next));
}

/** The words a line has, or undefined for one that has none or is not understood. */
function wordsOf(value: unknown): WordsState | undefined {
  const { n, rows, marked, before, after, text } = (value !== null && typeof value === "object" ? value : {}) as Record<string, unknown>;
  if (typeof n !== "number" || !Array.isArray(rows) || !rows.every((row) => typeof row === "string")) {
    return undefined;
  }
  return { number: n, rows, marked: typeof marked === "number" ? marked : undefined, hasBefore: before === true, hasAfter: after === true, text: typeof text === "string" ? text : undefined };
}

/** The desktops a line names, or undefined for one that is not understood. */
function desktopsOf(value: unknown): DesktopRow | undefined {
  const { all, inSight } = (value !== null && typeof value === "object" ? value : {}) as { all?: unknown; inSight?: unknown };
  const isRow = Array.isArray(all) && all.every((n) => typeof n === "number") && typeof inSight === "number" && all.includes(inSight);
  return isRow ? { all, inSight } : undefined;
}

function publishAwake(next: Awake | undefined): void {
  if (JSON.stringify(next) === JSON.stringify(awake)) {
    return;
  }
  awake = next;
  awakeListeners.forEach((listener) => listener(next));
}

/** What a line says keeps the screen on, or undefined for one that says nothing of it. */
function awakeOf(value: unknown, until: unknown): Awake | undefined {
  if (!Array.isArray(value)) {
    return undefined;
  }
  const apps = value.flatMap((app: unknown) => {
    const { id, stopped } = (app !== null && typeof app === "object" ? app : {}) as { id?: unknown; stopped?: unknown };
    return typeof id === "string" ? [{ id, isStopped: stopped === true }] : [];
  });
  return { apps, until: typeof until === "number" ? until : undefined };
}

function publishGame(next: GameMode | undefined): void {
  if (JSON.stringify(next) === JSON.stringify(game)) {
    return;
  }
  game = next;
  gameListeners.forEach((listener) => listener(next));
}

/** The game a line names, or undefined for one that names none. */
function gameOf(value: unknown): GameMode | undefined {
  const { id, on, stopped } = (value !== null && typeof value === "object" ? value : {}) as { id?: unknown; on?: unknown; stopped?: unknown };
  return typeof id === "string" ? { id, isOn: on === true, isStopped: stopped === true } : undefined;
}

/** The area a line names, or undefined for one that is not understood. */
function areaOf(value: unknown): DesktopArea | undefined {
  const { end, backs, why } = (value !== null && typeof value === "object" ? value : {}) as { end?: unknown; backs?: unknown; why?: unknown };
  return typeof end === "number" && typeof backs === "number" ? { end, backs, why: typeof why === "string" ? why : undefined } : undefined;
}

/** The apps a line says are to be started; none for one that is not understood. */
function restoreListOf(value: unknown, field: "start" | "offer"): readonly string[] {
  const list = value !== null && typeof value === "object" ? (value as Record<string, unknown>)[field] : undefined;
  return Array.isArray(list) ? list.filter((id): id is string => typeof id === "string") : [];
}

/** `line`: the same one again is no change. */
function publishApps(told: ToldApps | undefined, line: string): void {
  if (line === toldAppsLine) {
    return;
  }
  toldAppsLine = line;
  toldApps = told;
  appsListeners.forEach((listener) => listener(told));
}

function appsOf({ apps, programs, focus: value }: Record<string, unknown>): ToldApps {
  const rows = (v: unknown) => (Array.isArray(v) ? v : []) as readonly (Record<string, unknown> | null)[];
  const openingOf = (v: unknown): ToldApp["opening"] => {
    const { since, late } = (v ?? {}) as { since?: unknown; late?: unknown };
    return typeof since === "number" ? { since, isLate: late === true } : undefined;
  };
  const { id, program } = (value ?? {}) as { id?: unknown; program?: unknown };
  return {
    apps: rows(apps).flatMap((row) =>
      typeof row?.id === "string" && typeof row.windows === "number"
        ? [{ id: row.id, windows: row.windows, answers: row.answers !== false, opening: openingOf(row.opening), waitingSince: typeof row.waiting === "number" ? row.waiting : undefined, of: typeof row.of === "string" ? row.of : undefined, ownWindows: typeof row.ownWindows === "number" ? row.ownWindows : undefined }]
        : []),
    programs: rows(programs).flatMap((row) =>
      typeof row?.program === "number" && typeof row.windows === "number"
        ? [{ program: row.program, claimed: focusOf(row) ?? { appId: "", title: typeof row.title === "string" ? row.title : "" }, windows: row.windows, answers: row.answers !== false }]
        : []),
    focus: typeof id === "string" ? { id } : typeof program === "number" ? { program } : undefined,
  };
}

/** `value`: a state line's `windows`. Read only when it is another than before, as most lines are for
 *  something else. */
function publishWindows(value: unknown): void {
  const line = JSON.stringify(value) ?? "";
  if (line === toldWindowsLine) {
    return;
  }
  toldWindowsLine = line;
  toldWindows = windowsOf(value);
  windowsListeners.forEach((listener) => listener(toldWindows));
}

/** A picture's size, or undefined for what is none. */
function sizeOf(value: unknown): readonly [number, number] | undefined {
  const [width, height] = Array.isArray(value) ? (value as unknown[]) : [];
  return typeof width === "number" && typeof height === "number" && width > 0 && height > 0 ? [width, height] : undefined;
}

/** The windows a line names, or undefined for one that says nothing of them. */
function windowsOf(value: unknown): readonly ToldWindow[] | undefined {
  if (!Array.isArray(value)) {
    return undefined;
  }
  return value.flatMap((row: unknown) => {
    const { window, id, program, title, front, minimized, fullscreen, moving, coming, picture } = (row !== null && typeof row === "object" ? row : {}) as Record<string, unknown>;
    const app = typeof id === "string" ? { id } : typeof program === "number" ? { program } : undefined;
    return typeof window === "number" && app !== undefined ? [{ window, app, title: typeof title === "string" ? title : "", isInFront: front === true, isMinimized: minimized === true, isFullscreen: fullscreen === true, isMoving: moving === true, isComing: coming === true, picture: sizeOf(picture) }] : [];
  });
}

/** The focus a line names, or undefined for a line that names none or is not understood. */
function focusOf(value: unknown): FocusedApp | undefined {
  if (value === null || typeof value !== "object") {
    return undefined;
  }
  const { app_id: appId, title } = value as { app_id?: unknown; title?: unknown };
  return typeof appId === "string" && appId !== "" ? { appId, title: typeof title === "string" ? title : "" } : undefined;
}

function openFeed(): void {
  if (isOpened) {
    return;
  }
  isOpened = true;
  const fd = shellFeed();
  if (fd === undefined) {
    return;
  }
  let socket: Socket;
  try {
    socket = new Socket({ fd, readable: true, writable: false });
  } catch (e) {
    log(`[shell-feed] the compositor's feed could not be opened: ${(e as Error).message}`);
    return;
  }
  let pending = "";
  let version: number | undefined;
  let hasSaidBadLine = false;
  const read = (line: string) => {
    let message: Record<string, unknown>;
    try {
      message = JSON.parse(line);
    } catch {
      if (!hasSaidBadLine) {
        hasSaidBadLine = true;
        // (Nothing of it: it may have a window's title.)
        log(`[shell-feed] a line of the compositor's feed is not JSON, and lines like it are skipped: ${line.length} characters`);
      }
      return;
    }
    if (message === null || typeof message !== "object") {
      return;
    }
    if ("feed" in message) {
      version = typeof message.feed === "number" ? message.feed : undefined;
      if (version !== FEED_VERSION) {
        log(`[shell-feed] the compositor's feed is version ${String(message.feed)}, this program reads ${FEED_VERSION}: nothing of it is shown`);
      }
    }
    if (version !== FEED_VERSION) {
      return;
    }
    // A state line, which every one of them names the focus: a compositor that says no `locked` in
    // it has nothing of the column's to keep behind a lock. Before the area: what the lock closes is
    // not seen.
    if ("focus" in message) {
      // (Before the lock too: as that ends, the notices that wait for a game to end would come.)
      publishGame(gameOf(message.game));
      publishLocked(message.locked === true);
      publishBehind(message.behind === true);
      publishCanLock(message.canLock === true);
      publishReader(typeof message.reader === "boolean" ? message.reader : undefined);
      areLevelsWanted = message.levels === true;
      publishEnding(endingOf(message.canEnd, message.ending));
      publishFocus(focusOf(message.focus));
      publishFront(frontOf(message.focus));
      publishAwake(awakeOf(message.awake, message.awakeUntil));
      publishMemory(pausedMemoryOf(message.memory));
      publishWindows(message.windows);
      publishDockKeys(typeof message.dockKeys === "number" ? message.dockKeys : undefined);
    }
    if (Array.isArray(message.apps)) {
      const { apps, programs, focus: value } = message;
      const { id, program } = (value ?? {}) as { id?: unknown; program?: unknown };
      publishApps(appsOf(message), JSON.stringify([apps, programs, id, program]));
    }
    if (typeof message.capsLock === "boolean") {
      publishCapsLock(message.capsLock);
    }
    if (typeof message.key === "string" && SYSTEM_KEYS.has(message.key)) {
      const key = message.key as SystemKey;
      const isRepeat = message.repeat === true;
      keyListeners.forEach((listener) => listener(key, isRepeat));
    }
    if (message.memory === "refused") {
      memoryRefusedListeners.forEach((listener) => listener());
    }
    if (message.waiting === "question" || message.waiting === "banner" || message.waiting === "nothing") {
      const place = message.waiting;
      waitingListeners.forEach((listener) => listener(place));
    }
    if (typeof message.app_menu === "string" && typeof message.n === "number") {
      endHandOver(message.n, message.app_menu === "now");
    }
    if (message.quit === "refused" || message.quit === "kept" || message.quit === "pressed") {
      const said = { word: message.quit, by: message.by as QuitSender, appId: typeof message.id === "string" ? message.id : undefined } as const;
      quitListeners.forEach((listener) => listener(said));
    }
    if (message.end === "refused") {
      endRefusedListeners.forEach((listener) => listener());
    }
    const order = LEAVE_ORDERS.find((o) => o === message.leave);
    const { join, n, by } = message;
    // By this machine's clock, as the line may have lain here while this program stood still.
    const isLate = () => typeof by !== "number" || Number(process.hrtime.bigint() / 1_000_000n) > by;
    if (order !== undefined && typeof n === "number") {
      if (order !== "back" && isLate()) {
        sayLeaves("failed", n);
      } else {
        leaveListeners.forEach((listener) => listener(order, n));
      }
    }
    if (typeof join === "string" && typeof n === "number") {
      joinListeners.forEach((listener) => listener({ savedId: join, number: n, isLate }));
    }
    if ("switcher" in message) {
      publishSwitcher(switcherOf(message.switcher));
    }
    if ("words" in message) {
      publishWords(wordsOf(message.words));
    }
    if ("question" in message) {
      publishQuestion(questionOf(message.question));
    }
    if ("restore" in message) {
      publishAppsToStart(restoreListOf(message.restore, "start"));
      publishAppsOffered(restoreListOf(message.restore, "offer"));
      publishReopening(message.restore);
    }
    if ("area" in message) {
      publishArea(areaOf(message.area));
    }
    if (typeof message.wakes === "number") {
      publishWakes(message.wakes);
    }
    if ("desktops" in message) {
      publishDesktops(desktopsOf(message.desktops));
      // (Beside it, and left out for a person with one way to type.)
      publishTyping(typingOf(message.typing));
    }
    if (message.launcher === "wanted") {
      launcherListeners.forEach((listener) => listener("wanted"));
    } else if (message.launcher === "opened" || message.launcher === "closed") {
      opensLauncherOnPress = message.launcherOnPress === true;
      // (Before "opened": what is shown then.)
      publishLauncherView(message.launcherView, message.launcherViews);
      publishLauncher(message.launcher, typeof message.launcherOpenings === "number" ? message.launcherOpenings : undefined);
    }
  };
  socket.setEncoding("utf8");
  socket.on("data", (chunk: string) => {
    const lines = (pending + chunk).split("\n");
    pending = lines.pop() ?? "";
    if (pending.length > MOST_PENDING) {
      log(`[shell-feed] the compositor's feed sent ${pending.length} characters with no line end; dropped`);
      pending = "";
    }
    lines.filter((line) => line.trim() !== "").forEach(read);
  });
  socket.on("error", (e) => log(`[shell-feed] the compositor's feed failed: ${e.message}`));
  socket.on("close", () => {
    log("[shell-feed] the compositor's feed ended: nothing of it is shown");
    publishFocus(undefined);
    publishFront(undefined);
    [...handOvers.keys()].forEach((n) => endHandOver(n, false));
    publishCapsLock(undefined);
    publishArea(undefined);
    publishDesktops(undefined);
    publishTyping(undefined);
    publishAwake(undefined);
    publishGame(undefined);
    publishAppsToStart([]);
    publishCanLock(false);
    areLevelsWanted = false;
    publishEnding({ canEnd: false, left: undefined });
    publishSwitcher(undefined);
    publishWords(undefined);
    publishApps(undefined, "");
    publishWindows(undefined);
    publishQuestion(undefined);
    publishMemory(undefined);
  });
}

//
// Watching it.
//

/** The focused app now, and each change of it; returns the way to stop. */
export function watchFocus(listener: (app: FocusedApp | undefined) => void): { readonly now: FocusedApp | undefined; readonly stop: () => void } {
  openFeed();
  focusListeners.add(listener);
  return { now: focus, stop: () => focusListeners.delete(listener) };
}

/** The window in front and where its menus are (undefined: none is, or the compositor does not say), and each
 *  change of it; returns the way to stop. For @rouge-kit/shell-app-menus. */
export function watchFrontWindow(listener: (front: FrontWindow | undefined) => void): { readonly now: FrontWindow | undefined; readonly stop: () => void } {
  openFeed();
  frontListeners.add(listener);
  return { now: front, stop: () => frontListeners.delete(listener) };
}

/** Hands over to a window (`FrontWindow.window`), for an item of its menus that the person chose with a press on
 *  this program: what is open of this program goes, and the window has the keyboard. Whether the item may run in
 *  it now: only in the window that is in front, once a press, and only if it is so within a second. `keys`: the shortcut of a
 *  declared menu's row, which the compositor presses there itself; true once it has. */
export function handOverTo(window: number, keys?: readonly string[]): Promise<boolean> {
  // (To a compositor that told of no such window it is no word, and it would hear nothing more.)
  if (front === undefined || !Number.isSafeInteger(window) || window < 0) {
    return Promise.resolve(false);
  }
  const n = ++lastHandOver;
  return new Promise((resolve) => {
    handOvers.set(n, resolve);
    if (!sayBack("an item of an app's menus could not be told", { app_menu: "press", window, n, keys })) {
      endHandOver(n, false);
    }
  });
}

/** Caps Lock now (undefined: not known), and each change of it; returns the way to stop. */
export function watchCapsLock(listener: (isOn: boolean | undefined) => void): { readonly now: boolean | undefined; readonly stop: () => void } {
  openFeed();
  capsLockListeners.add(listener);
  return { now: capsLock, stop: () => capsLockListeners.delete(listener) };
}

/** Each system key the desktop acts on, as it is pressed or repeats (an event, not a state); returns
 *  the way to stop. */
export function watchSystemKeys(listener: (key: SystemKey, isRepeat: boolean) => void): () => void {
  openFeed();
  keyListeners.add(listener);
  return () => keyListeners.delete(listener);
}

/** What a system key made of a level, for the locked screen, where the bar's pill is not seen: the
 *  compositor passes it on just after such a key alone. Sent only while it asks for it, which is while
 *  the screen is locked. */
export function sayLevel({ kind, level, isMuted }: SystemLevel): void {
  // (A line with no number in it ends what the compositor hears from this program.)
  if (areLevelsWanted && Number.isFinite(level)) {
    const at = Math.round(Math.min(1, Math.max(0, level)) * 10_000);
    sayBack("a level could not be said", { level: kind, at, muted: isMuted });
  }
}

/** Each press of the key that goes to what waits, Control-Command-N (an event, not a state): put the
 *  focus on the first control there, or show where notifications stay. Not told as the key gives the
 *  keyboard back. Returns the way to stop. */
export function watchWaitingKey(listener: (place: WaitingPlace) => void): () => void {
  openFeed();
  waitingListeners.add(listener);
  return () => waitingListeners.delete(listener);
}

/** How the launcher's panel stands (undefined: the compositor does not show one), and each thing that
 *  becomes of it, in order; returns the way to stop. */
export function watchLauncher(listener: (event: LauncherEvent) => void): { readonly now: LauncherState | undefined; readonly stop: () => void } {
  openFeed();
  launcherListeners.add(listener);
  return { now: launcher, stop: () => launcherListeners.delete(listener) };
}

/** How often the panel was opened, this time included: which opening of it an app is started from. */
export function launcherOpening(): number | undefined {
  return launcherOpenings;
}

/** Opens the launcher's panel, for a press of the person's on this program's own button for it: the
 *  compositor takes one word a press, and only such. While the panel is there, a press on that button
 *  closes it and never reaches the program. A compositor that does not know the word is told
 *  nothing. */
export function openLauncher(): void {
  if (opensLauncherOnPress) {
    sayBack("the launcher could not be opened", { launcher: "open" });
  }
}

/** What the launcher's panel is to show (undefined: the compositor knows of one view only), and each change of
 *  it, which can come before the panel is shown; returns the way to stop. */
export function watchLauncherView(listener: (told: ToldLauncherView) => void): { readonly now: ToldLauncherView | undefined; readonly stop: () => void } {
  openFeed();
  launcherViewListeners.add(listener);
  return { now: launcherView, stop: () => launcherViewListeners.delete(listener) };
}

/** The panel's picture of what it was told with this `number` is with the compositor, which may have the panel
 *  wait for it, off the screen. */
export function sayLauncherDrawn(number: number): void {
  sayBack("what the launcher has drawn could not be told", { launcher: "drawn", n: number });
}

/** Has the panel show this, for a press of the person's on this program, each good for one. It opens if it is
 *  not there. `watchLauncherView` says when it is so. */
export function goToLauncherView(view: LauncherView): void {
  if (launcherView !== undefined) {
    sayBack("the launcher could not be turned", { launcher: "open", view });
  }
}

/** Asks for the launcher's panel back, as an app that was started from it, at that `opening`, did not
 *  open. The compositor shows it only for the last app started, while nobody has the keyboard for it
 *  and nothing was typed meanwhile; what became of it comes to `watchLauncher`. To be called once
 *  that has said `closed`: before, it is refused. */
export function askForLauncher(opening: number | undefined): void {
  if (opening !== undefined) {
    sayBack("the launcher could not be asked for", { launcher: "open", opening });
  }
}

/** How each app is (undefined: the compositor does not say), and each change of it; returns the way to
 *  stop. For @rouge-kit/shell-app-states, which joins it with how their starts went. */
export function watchApps(listener: (told: ToldApps | undefined) => void): { readonly now: ToldApps | undefined; readonly stop: () => void } {
  openFeed();
  appsListeners.add(listener);
  return { now: toldApps, stop: () => appsListeners.delete(listener) };
}

/** Has the compositor ask the app `id` whether it answers, or every one: at a press on its icon or its
 *  menu, and once a second while a list of the apps is open. What it finds comes to `watchApps`. */
export function askApps(id?: string): void {
  sayBack("the apps could not be asked", { apps: "ask", id });
}

/** Ends a program that is no app (`ToldProgram.program`), by force after 2 s: the person's own word
 *  alone. An app is ended by `forceQuit` (@rouge-kit/system). */
export function endProgram(program: number): void {
  sayBack("a program could not be ended", { apps: "end", program });
}

/** The longest line that the compositor hears, in bytes (feed.rs, `HEARD_MAX`). At a longer one it
 *  hears nothing more of this program. */
const HEARD_MAX = 512;
/** The most apps that the compositor takes in one order (apps.rs, `QUIT`). */
const QUIT_MOST = 64;

/** What gives an order to quit: none takes back another's. */
export type QuitSender = "disk" | "dock" | "bar" | "link";

/** Has the compositor ask every window of these apps to close, at a press of the person's on this
 *  program; with none, takes back every order of `by`. It takes the place of one of `by` for the same apps, and
 *  stands beside the others. An app's unsaved question comes forward by itself.
 *  Returns the apps of the order: those that fit in one line, as one press is one order. */
export function quitApps(by: QuitSender, ids: readonly string[]): readonly string[] {
  const sent = [...ids];
  while (sent.length > QUIT_MOST || Buffer.byteLength(JSON.stringify({ apps: "quit", by, ids: sent })) > HEARD_MAX) {
    sent.pop();
  }
  sayBack("the apps could not be asked to quit", { apps: "quit", by, ids: sent });
  return sent;
}

/** Hides the app whose window `window` is (`FrontWindow.window`), or with "others" every other app, at a press
 *  of the person's on this program: its windows leave the screen until it is chosen again. */
export function hideApps(which: "app" | "others", window: number): void {
  sayBack("the apps could not be hidden", { hide: which, window });
}

/** The window under the bar (`FrontWindow.window`, while it is `isFullScreen`) leaves full screen, at a press
 *  of the person's on this program. */
export function leaveFullScreen(window: number): void {
  sayBack("full screen could not be left", { full_screen: "leave", window });
}

/** Brings back every window that hiding took, at a press of the person's on this program. */
export function showHiddenApps(): void {
  sayBack("the hidden apps could not be shown", { hide: "none" });
}

/** What the compositor says of an order of `by`: it was not taken, or a window of the app `appId` stays
 *  (its question was answered with no, or it did not close), or, to the disk's order alone, the person
 *  pressed something that was no dialog of those apps, so that a window may go by their own hand. */
export interface QuitSaid {
  readonly by: QuitSender;
  readonly word: "refused" | "kept" | "pressed";
  readonly appId: string | undefined;
}

/** Each of those lines; returns the way to stop. */
export function watchQuit(listener: (said: QuitSaid) => void): () => void {
  openFeed();
  quitListeners.add(listener);
  return () => quitListeners.delete(listener);
}

/** The person's windows, the one used last first (undefined: the compositor does not say, as behind the
 *  lock), and each change of them; returns the way to stop. */
export function watchWindows(listener: (windows: readonly ToldWindow[] | undefined) => void): { readonly now: readonly ToldWindow[] | undefined; readonly stop: () => void } {
  openFeed();
  windowsListeners.add(listener);
  return { now: toldWindows, stop: () => windowsListeners.delete(listener) };
}

/** Has a window come forward with the keyboard, and its desktop with it (`ToldWindow.window`), minimized
 *  or not: for a press of the person's on this program, each good for one. */
export function bringWindow(window: number): void {
  if (isWindowNumber(window)) {
    sayBack("a window could not be brought forward", { bring: window });
  }
}

/** Has a window come forward too, and the pointer move it with no button held: until a press or Return
 *  puts it down, or Escape puts it back. Its app need not answer. By the same rules, and not for a window
 *  that is minimized or full screen. */
export function moveWindow(window: number): void {
  if (isWindowNumber(window)) {
    sayBack("a window could not be moved", { move: window });
  }
}

/** Anything else is no word to the compositor, which would hear nothing more of this program. */
const isWindowNumber = (window: number): boolean => toldWindows !== undefined && Number.isSafeInteger(window) && window >= 0;

/** For the dock: each change of `dockKeys`, for `useSyncExternalStore`. Returns the way to stop. */
export function watchDockKeys(listener: () => void): () => void {
  openFeed();
  dockKeysListeners.add(listener);
  return () => dockKeysListeners.delete(listener);
}

/** How often Control-F3 has brought the dock the keyboard, while it has it; undefined while it has not. */
export function dockKeysNow(): number | undefined {
  return dockKeys;
}

/** The dock has opened something: the keyboard that was brought to it goes back to the window that had it.
 *  Nothing where it has none. */
export function leaveDock(): void {
  if (dockKeys !== undefined) {
    sayBack("the keyboard could not be given back", { dock: "leave" });
  }
}

/** For the piece that has the launcher, at a press of the person's on it: the keyboard goes to the dock, as
 *  Control-F3 does. Says whether the order was sent. */
export function askForDockKeys(): boolean {
  return sayBack("the keyboard could not be brought to the dock", { toDock: true });
}

/** Has a dock that hides shown for a moment: there is something in it to be seen now. It is heard once in
 *  10 seconds, and not while a window covers the screen; for a dock that does not hide it is nothing. */
export function showDock(): void {
  if (toldWindows !== undefined) {
    sayBack("the dock could not be shown", { dock: "look" });
  }
}

/** For the dock, first thing at a press that starts or opens something. Gives the way to say that nothing
 *  comes of it: no window is waited for then, and the keyboard, which nobody has meanwhile, goes back to
 *  the window that had it. It counts only for the last start told of. */
export function sayStarting(): () => void {
  if (toldWindows === undefined) {
    return () => {};
  }
  const number = (starts += 1);
  sayBack("the start could not be told", { starts: number });
  return () => void sayBack("it could not be told that nothing opens", { unopened: number });
}

/** One line to the compositor. Beside the socket that reads: a compositor that hears nothing refuses it
 *  here, and the feed goes on. `failed`: what is logged then. Whether it was sent. */
function sayBack(failed: string, line: object): boolean {
  const fd = shellFeed();
  if (fd === undefined) {
    return false;
  }
  try {
    writeSync(fd, `${JSON.stringify(line)}\n`);
    return true;
  } catch (e) {
    log(`[shell-feed] ${failed}: ${(e as Error).message}`);
    return false;
  }
}

/** The apps of the last session that are to be started now, and each change of the list; returns the
 *  way to stop. */
export function watchAppsToStart(listener: (start: readonly string[]) => void): { readonly now: readonly string[]; readonly stop: () => void } {
  openFeed();
  restoreListeners.add(listener);
  return { now: appsToStart, stop: () => restoreListeners.delete(listener) };
}

/** The apps of the last session that are offered to the person, and each change of the list; returns
 *  the way to stop. */
export function watchAppsOffered(listener: (offer: readonly string[]) => void): { readonly now: readonly string[]; readonly stop: () => void } {
  openFeed();
  offerListeners.add(listener);
  return { now: appsOffered, stop: () => offerListeners.delete(listener) };
}

/** The person's answer to the offer: they want the apps, or none of them. */
export function sayOfOffer(word: "open" | "dismiss"): void {
  const fd = shellFeed();
  if (fd === undefined) {
    return;
  }
  try {
    writeSync(fd, `${JSON.stringify({ restore: word })}\n`);
  } catch (e) {
    log(`[shell-feed] the compositor could not be told of the offer: ${(e as Error).message}`);
  }
}

/** Each thing that the person starts at the locked screen, with the order's number (T2219), but for one that is
 *  too late to begin; returns the way to stop. */
export function watchLeave(listener: (order: LeaveOrder, number: number) => void): () => void {
  openFeed();
  leaveListeners.add(listener);
  return () => leaveListeners.delete(listener);
}

/** Says why the one of that number came to nothing. Once another has begun it is passed over. */
export function sayLeaves(why: LeaveRefusal, number: number): void {
  sayBack("the locked screen could not be told why the computer stays on", { leaves: why, n: number });
}

/** Each saved network that the person presses on at the locked screen (T2219); returns the way to stop. */
export function watchJoin(listener: (order: JoinOrder) => void): () => void {
  openFeed();
  joinListeners.add(listener);
  return () => joinListeners.delete(listener);
}

/** Says what became of the one of that number, as `sayLeaves`. */
export function sayJoins(end: JoinEnd, number: number): void {
  sayBack("the locked screen could not be told of its network", { joins: end, n: number });
}

/** Says of an app that was to be started that it runs, or that it could not be or has ended. */
export function sayOfApp(word: "started" | "failed", id: string): void {
  const fd = shellFeed();
  if (fd === undefined) {
    return;
  }
  try {
    writeSync(fd, `${JSON.stringify({ restore: word, id })}\n`);
  } catch (e) {
    log(`[shell-feed] the compositor could not be told of an app of the last session: ${(e as Error).message}`);
  }
}

function sayOfReopening(word: "setting" | "end", isOn: boolean): void {
  const fd = shellFeed();
  // A compositor that has said nothing of apps that come back takes no word of them, and stops
  // hearing a program that says one (its piece file has no `restores`).
  if (fd === undefined || reopening === undefined) {
    return;
  }
  try {
    writeSync(fd, `${JSON.stringify({ restore: word, on: isOn })}\n`);
  } catch (e) {
    log(`[shell-feed] the compositor could not be told whether apps are opened again: ${(e as Error).message}`);
  }
}

/** The person's setting as the compositor has it, at each change, and only of a compositor that
 *  brings apps back; returns the way to stop. */
export function watchReopening(listener: (isOn: boolean) => void): { readonly now: boolean | undefined; readonly stop: () => void } {
  openFeed();
  reopenListeners.add(listener);
  return { now: reopening, stop: () => reopenListeners.delete(listener) };
}

/** Says the person's setting, whether the apps that were open are opened again (T1806). */
export function sayReopenSetting(isOn: boolean): void {
  sayOfReopening("setting", isOn);
}

/** Says the answer for the end that is coming, and no other: the box in the question before it. */
export function sayReopenAfterEnd(isOn: boolean): void {
  sayOfReopening("end", isOn);
}

/** The choice of an app now (undefined: none is made), and each change of it; returns the way to
 *  stop. */
export function watchSwitcher(listener: (state: SwitcherState | undefined) => void): { readonly now: SwitcherState | undefined; readonly stop: () => void } {
  openFeed();
  switcherListeners.add(listener);
  return { now: switcher, stop: () => switcherListeners.delete(listener) };
}

/** Says a line about the row of apps, while one is told of: a compositor that says none is told
 *  nothing. */
function sayOfSwitcher(line: object): void {
  const fd = shellFeed();
  if (fd === undefined || switcher === undefined) {
    return;
  }
  try {
    writeSync(fd, `${JSON.stringify(line)}\n`);
  } catch (e) {
    log(`[shell-feed] the compositor could not be told of the row of apps: ${(e as Error).message}`);
  }
}

/** The picture of the state `number` is with the compositor. */
export function saySwitcherDrawn(number: number): void {
  sayOfSwitcher({ switcher: "drawn", n: number });
}

/** The app at `index` of the state `number` was pressed on. */
export function chooseSwitched(number: number, index: number): void {
  sayOfSwitcher({ switcher: "choose", n: number, at: index });
}

/** The words that a typing method offers now (undefined: none), and each change of them; returns the way
 *  to stop. */
export function watchWords(listener: (state: WordsState | undefined) => void): { readonly now: WordsState | undefined; readonly stop: () => void } {
  openFeed();
  wordsListeners.add(listener);
  return { now: words, stop: () => wordsListeners.delete(listener) };
}

/** Says a line about the list of words, while there are some. */
function sayOfWords(line: object): void {
  const fd = shellFeed();
  if (fd === undefined || words === undefined) {
    return;
  }
  try {
    writeSync(fd, `${JSON.stringify(line)}\n`);
  } catch (e) {
    log(`[shell-feed] the compositor could not be told of the list of words: ${(e as Error).message}`);
  }
}

/** The picture of the words `number` is with the compositor. */
export function sayWordsDrawn(number: number): void {
  sayOfWords({ words: "drawn", n: number });
}

/** The word at `index` of the words `number` was pressed on. */
export function chooseWord(number: number, index: number): void {
  sayOfWords({ words: "choose", n: number, at: index });
}

/** The desktop's end edge now (undefined: the compositor cannot move it), and each change of it;
 *  returns the way to stop. */
export function watchDesktopArea(listener: (area: DesktopArea | undefined) => void): { readonly now: DesktopArea | undefined; readonly stop: () => void } {
  openFeed();
  areaListeners.add(listener);
  return { now: area, stop: () => areaListeners.delete(listener) };
}

/** The desktops of the bar's screen (undefined: the compositor has one and no more), and each change
 *  of them; returns the way to stop. */
export function watchDesktops(listener: (row: DesktopRow | undefined) => void): { readonly now: DesktopRow | undefined; readonly stop: () => void } {
  openFeed();
  desktopListeners.add(listener);
  return { now: desktops, stop: () => desktopListeners.delete(listener) };
}

/** The ways the person types (undefined: one and no more), and each change of them; returns the way
 *  to stop. */
export function watchTyping(listener: (typing: TypingState | undefined) => void): { readonly now: TypingState | undefined; readonly stop: () => void } {
  openFeed();
  typingListeners.add(listener);
  return { now: typing, stop: () => typingListeners.delete(listener) };
}

/** Whether the screen is locked (undefined: not said yet), and each change of it; returns the way
 *  to stop. Without a feed there is no lock. */
export function watchLocked(listener: (isLocked: boolean) => void): { readonly now: boolean | undefined; readonly stop: () => void } {
  openFeed();
  lockedListeners.add(listener);
  return { now: shellFeed() === undefined ? false : locked, stop: () => lockedListeners.delete(listener) };
}

/** Calls `listener` each time the computer wakes, or its sleep was called off; returns the way to stop. For
 *  what shows the time of day, as a timer stands still in a sleep: `lookAtClock` (@rouge-kit/system). */
export function watchWakes(listener: () => void): () => void {
  openFeed();
  wakeListeners.add(listener);
  return () => wakeListeners.delete(listener);
}

/** Whether another person's session is in front of this one (undefined: not said yet), and each change
 *  of it; returns the way to stop. Only the program with the system keys is told. */
export function watchBehind(listener: (isBehind: boolean) => void): { readonly now: boolean | undefined; readonly stop: () => void } {
  openFeed();
  behindListeners.add(listener);
  return { now: shellFeed() === undefined ? false : behind, stop: () => behindListeners.delete(listener) };
}

/** Whether an order to lock is taken now: a password can be checked, and this program is the one
 *  whose file says `may_lock` (undefined: not said yet); and each change of it. Returns the way to
 *  stop. Without a feed there is no lock. */
export function watchCanLock(listener: (canLock: boolean) => void): { readonly now: boolean | undefined; readonly stop: () => void } {
  openFeed();
  canLockListeners.add(listener);
  return { now: shellFeed() === undefined ? false : canLock, stop: () => canLockListeners.delete(listener) };
}

/** Whether the screen reader is on, for the piece that takes the system keys, and each change of it
 *  (T2603). Undefined where the compositor cannot turn it on, or has not said yet. Returns the way to
 *  stop. */
export function watchReader(listener: (isOn: boolean | undefined) => void): { readonly now: boolean | undefined; readonly stop: () => void } {
  openFeed();
  readerListeners.add(listener);
  return { now: isReaderOn, stop: () => readerListeners.delete(listener) };
}

/** Turns the screen reader on or off, as Command-F5 does. Says whether the order was sent. */
export function askForReader(isOn: boolean): boolean {
  const fd = shellFeed();
  if (fd === undefined || isReaderOn === undefined) {
    return false;
  }
  try {
    writeSync(fd, `${JSON.stringify({ reader: isOn ? "on" : "off" })}\n`);
    return true;
  } catch (e) {
    log(`[shell-feed] the screen reader could not be turned ${isOn ? "on" : "off"}: ${(e as Error).message}`);
    return false;
  }
}

/** Whether an end can be ordered and what is left of an order, and each change; returns the way
 *  to stop. */
export function watchEnding(listener: (ending: Ending) => void): { readonly now: Ending; readonly stop: () => void } {
  openFeed();
  endingListeners.add(listener);
  return { now: ending, stop: () => endingListeners.delete(listener) };
}

/** Each order of an end that was not taken; returns the way to stop. */
export function watchEndRefused(listener: () => void): () => void {
  openFeed();
  endRefusedListeners.add(listener);
  return () => endRefusedListeners.delete(listener);
}

/** `begins` and `later` need a press of the person's on this program; `back` takes the order back. `number`: the
 *  end is for what was started at the locked screen, which needs no press. Says whether the line was sent. */
export function orderEnd(word: "begins" | "later" | "back", number?: number): boolean {
  const fd = shellFeed();
  if (fd === undefined || !ending.canEnd) {
    return false;
  }
  try {
    writeSync(fd, `${JSON.stringify({ end: word, n: number })}\n`);
    return true;
  } catch (e) {
    log(`[shell-feed] the end could not be ordered: ${(e as Error).message}`);
    return false;
  }
}

/** Orders the screen locked, for a press of the person's on this program's menu (the compositor takes
 *  one order a press, and only such). Says whether the order was sent: where it cannot be taken it
 *  is not. `watchLocked` says when it is. */
export function askForLock(): boolean {
  const fd = shellFeed();
  if (fd === undefined || canLock !== true) {
    return false;
  }
  try {
    writeSync(fd, `${JSON.stringify({ lock: "now" })}\n`);
    return true;
  } catch (e) {
    log(`[shell-feed] the screen could not be locked: ${(e as Error).message}`);
    return false;
  }
}

/** What keeps the screen on now (undefined: not known, and nothing can be done about it), and each
 *  change of it; returns the way to stop. */
export function watchAwake(listener: (awake: Awake | undefined) => void): { readonly now: Awake | undefined; readonly stop: () => void } {
  openFeed();
  awakeListeners.add(listener);
  return { now: awake, stop: () => awakeListeners.delete(listener) };
}

/** Says a line about what keeps the screen on to a compositor that has said `awake`; to any other,
 *  nothing. */
function sayOfAwake(line: object): void {
  const fd = shellFeed();
  if (fd === undefined || awake === undefined) {
    return;
  }
  try {
    writeSync(fd, `${JSON.stringify(line)}\n`);
  } catch (e) {
    log(`[shell-feed] the compositor could not be told what may keep the screen on: ${(e as Error).message}`);
  }
}

/** Stops an app from keeping the screen on, or allows it again. */
export function sayOfAwakeApp(word: "stop" | "allow", id: string): void {
  sayOfAwake({ awake: word, id });
}

/** Keeps the screen on for the person for `seconds`, an hour at most; 0 ends it. */
export function askToStayAwake(seconds: number): void {
  sayOfAwake({ awake: "hold", seconds });
}

/** The game that has game mode, or had it last, and each change of it; returns the way to stop. */
export function watchGameMode(listener: (game: GameMode | undefined) => void): { readonly now: GameMode | undefined; readonly stop: () => void } {
  openFeed();
  gameListeners.add(listener);
  return { now: game, stop: () => gameListeners.delete(listener) };
}

/** The person turned game mode off for that app, or on again. */
export function sayOfGameMode(word: "stop" | "allow", id: string): void {
  sayOfAwake({ game: word, id });
}

/** Says a line to a compositor that has said `area`; to any other, nothing: a line it does not know
 *  ends what it hears from the program. */
function sayOfArea(line: object): void {
  const fd = shellFeed();
  if (fd === undefined || area === undefined) {
    return;
  }
  try {
    writeSync(fd, `${JSON.stringify(line)}\n`);
  } catch (e) {
    log(`[shell-feed] the compositor could not be told of the desktop: ${(e as Error).message}`);
  }
}

/** Asks for the desktop's end edge to be `end` points in, or back (undefined). What became of it
 *  comes to `watchDesktopArea`. */
export function askForDesktopEdge(end: number | undefined): void {
  sayOfArea(end === undefined ? { area: "back" } : { area: "in", end });
}

/** Asks for a desktop of the row that the compositor told, by its number. What is shown comes to
 *  `watchDesktops`. */
export function askForDesktop(desktop: number): void {
  if (desktops !== undefined) {
    sayOfArea({ desktop });
  }
}

/** Asks for one of the ways of typing that the compositor told. What is on comes to `watchTyping`. */
export function askForTyping(method: TypingMethod): void {
  if (typing !== undefined) {
    sayOfArea({ method: "typing" in method ? { typing: method.typing } : { layout: method.layout, variant: method.variant } });
  }
}

/** Says whether motion is reduced, for all that the compositor moves. */
export function sayMotion(isReduced: boolean): void {
  sayOfArea({ motion: isReduced ? "reduced" : "full" });
}

/** What the compositor says of the question now (undefined: it has no such words for this program),
 *  and each change of it; returns the way to stop. */
export function watchQuestionFeed(listener: (feed: QuestionFeed | undefined) => void): { readonly now: QuestionFeed | undefined; readonly stop: () => void } {
  openFeed();
  questionListeners.add(listener);
  return { now: question, stop: () => questionListeners.delete(listener) };
}

/** Says a line about the question to a compositor that has said `question`; to any other, nothing: a
 *  line it does not know ends what it hears from the program. Returns whether the line was
 *  written. */
export function sayOfQuestion(line: QuestionLine): boolean {
  const fd = shellFeed();
  if (fd === undefined || question === undefined) {
    return false;
  }
  try {
    writeSync(fd, `${JSON.stringify(line)}\n`);
    return true;
  } catch (e) {
    log(`[shell-feed] the compositor could not be told of the question: ${(e as Error).message}`);
    return false;
  }
}

/** What is paused now because memory ran out (undefined: nothing is), and each change of it; returns
 *  the way to stop. */
export function watchPausedMemory(listener: (paused: PausedMemory | undefined) => void): { readonly now: PausedMemory | undefined; readonly stop: () => void } {
  openFeed();
  memoryListeners.add(listener);
  return { now: pausedMemory, stop: () => memoryListeners.delete(listener) };
}

/** Hears that an order was not taken; returns the way to stop. */
export function onMemoryOrderRefused(listener: () => void): () => void {
  memoryRefusedListeners.add(listener);
  return () => memoryRefusedListeners.delete(listener);
}

/** The picture of the state `number` is with the compositor. */
export function sayMemoryDrawn(number: number): void {
  sayOfMemory({ memory: "drawn", n: number });
}

/** Orders those units to end, or everything to go on, for the press that is under way. Of more units
 *  than one line has room for, the first ones: the others stay listed. Nothing is said while nothing is
 *  paused: a compositor without these words ends what it hears from the program at a line it does not
 *  know. Returns whether the line was written. */
export function orderOfMemory(order: { readonly end: readonly string[] } | "goOn"): boolean {
  if (order === "goOn") {
    return sayOfMemory({ memory: "goOn" });
  }
  let line = { memory: "end", ids: order.end };
  while (Buffer.byteLength(JSON.stringify(line)) > MOST_SAID) {
    line = { ...line, ids: line.ids.slice(0, -1) };
  }
  return sayOfMemory(line);
}

/** Says a line about what is paused, while something is. Returns whether it was written. */
function sayOfMemory(line: object): boolean {
  const fd = shellFeed();
  if (fd === undefined || pausedMemory === undefined) {
    return false;
  }
  try {
    writeSync(fd, `${JSON.stringify(line)}\n`);
    return true;
  } catch (e) {
    log(`[shell-feed] the compositor could not be told of the memory: ${(e as Error).message}`);
    return false;
  }
}
