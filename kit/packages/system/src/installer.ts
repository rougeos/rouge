// The service of the installer's stick (com.rougeos.Installer, T1619), for the installer's program and
// nothing else: an entry of its own, `@rouge-kit/system/installer`. Its names are those of the service's
// interface file (os/files/test-install/installer). What refuses another program is the service's socket,
// which answers the screens' user only.
import { followService, type ServiceAddress, type ServiceMethod } from "./serviceCall.ts";
import { countOf, fieldsOf, listOf, oneOf, textOf, truthOf } from "./serviceRead.ts";

//
// Types.
//

/** A thing to tell the person: a code that the screens have words of their own for, and its names. */
export interface InstallerNote {
  readonly code: string;
  readonly names: Readonly<Record<string, string>>;
  /** In English, for the log. Never shown. */
  readonly sentence: string;
}

export interface InstallerComputer {
  /** Why nothing can be installed here at all. */
  readonly refusal: InstallerNote | undefined;
  /** A drive of Windows has its protection paused: every ending says to start Windows once. */
  readonly shouldStartWindows: boolean;
}

export interface InstallerDisk {
  /** Never reused while the stick runs. */
  readonly id: number;
  readonly model: string | undefined;
  readonly serial: string | undefined;
  readonly sizeBytes: number;
  readonly verdict: "erase" | "erase_named" | "erase_shared" | "not_offered" | "not-known";
  readonly holds: readonly string[];
  readonly note: InstallerNote | undefined;
}

export interface InstallerProbe {
  readonly computer: InstallerComputer;
  readonly disks: readonly InstallerDisk[];
}

export interface InstallPlan {
  readonly plan: string;
  readonly disk: InstallerDisk;
  /** Drives of Windows on disks that stay, to be confirmed one by one. */
  readonly windows: readonly InstallerNote[];
  readonly shouldStartWindows: boolean;
  /** The installation sets the computer's start-up keys: said before erasing. */
  readonly willSetKeys: boolean;
  /** Our keys are in this computer already, and Secure Boot is off. */
  readonly isSecureBootOff: boolean;
  /** What to show before the last question. They stop nothing. */
  readonly warnings: readonly InstallerNote[];
}

export type InstallStep = "checking" | "erasing" | "formatting" | "copying" | "installing" | "verifying" | "finishing" | "not-known";

export interface InstallState {
  readonly state: "idle" | "running" | "installed" | "failed" | "not-known";
  readonly plan: InstallPlan | undefined;
  readonly step: InstallStep | undefined;
  /** In `checking` only, and only while it is waited for. */
  readonly percent: number | undefined;
  readonly note: InstallerNote | undefined;
  readonly isDiskUntouched: boolean;
  readonly shouldStartWindows: boolean;
  /** Whether the start-up keys are in, where the plan was to set them and the system is installed. Without
   *  them the installation is good all the same. */
  readonly keys: "protected" | "failed" | "not-known" | undefined;
  /** Why they are not. */
  readonly keysNote: InstallerNote | undefined;
}

/** What the person told the stick, for the installed computer's setup to start from. Only what was
 *  chosen is in it. */
export interface InstallAnswers {
  readonly language?: string;
  readonly keyboard?: { readonly layout: string; readonly variant: string };
  readonly accessibility?: { readonly largerText?: boolean; readonly moreContrast?: boolean; readonly lessMotion?: boolean };
}

//
// Constants.
//

const STEPS = ["checking", "erasing", "formatting", "copying", "installing", "verifying", "finishing"] as const;
const STATES = ["idle", "running", "installed", "failed"] as const;
const KEYS = ["protected", "failed"] as const;
const VERDICTS = ["erase", "erase_named", "erase_shared", "not_offered"] as const;

/** The unit of the stick names no other; a check names its stand-in's. */
const service: ServiceAddress = {
  interface: "com.rougeos.Installer",
  socket: { path: process.env.ROUGE_INSTALLER_SOCKET ?? "/run/rouge-installer/installer" },
};

//
// Readers.
//

const optional = <T>(value: unknown, read: (value: unknown) => T): T | undefined => (value === undefined || value === null ? undefined : read(value));

function readNote(value: unknown): InstallerNote {
  const o = fieldsOf(value);
  const names = Object.fromEntries(Object.entries(fieldsOf(o.names ?? {})).map(([name, text]) => [name, textOf(text)]));
  return { code: textOf(o.code), names, sentence: textOf(o.sentence) };
}

function readDisk(value: unknown): InstallerDisk {
  const o = fieldsOf(value);
  return {
    id: countOf(o.id),
    model: optional(o.model, textOf),
    serial: optional(o.serial, textOf),
    sizeBytes: countOf(o.size_bytes),
    verdict: oneOf(o.verdict, VERDICTS),
    holds: listOf(o.holds ?? [], textOf),
    note: optional(o.note, readNote),
  };
}

function readPlan(value: unknown): InstallPlan {
  const o = fieldsOf(value);
  return {
    plan: textOf(o.plan),
    disk: readDisk(o.disk),
    windows: listOf(o.windows ?? [], readNote),
    shouldStartWindows: truthOf(o.start_windows),
    willSetKeys: truthOf(o.protect ?? false),
    isSecureBootOff: o.protection === "turned_off",
    warnings: listOf(o.warnings ?? [], readNote),
  };
}

function readProbe(answer: unknown): InstallerProbe {
  const o = fieldsOf(answer);
  const computer = fieldsOf(o.computer);
  return {
    computer: { refusal: optional(computer.refusal, readNote), shouldStartWindows: truthOf(computer.start_windows) },
    disks: listOf(o.disks, readDisk),
  };
}

function readState(answer: unknown): InstallState {
  const o = fieldsOf(answer);
  return {
    state: oneOf(o.state, STATES),
    plan: optional(o.plan, readPlan),
    step: optional(o.step, step => oneOf(step, STEPS)),
    percent: optional(o.percent, countOf),
    note: optional(o.note, readNote),
    isDiskUntouched: truthOf(o.disk_untouched),
    shouldStartWindows: truthOf(o.start_windows),
    keys: optional(o.protection, keys => oneOf(keys, KEYS)),
    keysNote: optional(o.protection_note, readNote),
  };
}

//
// Methods.
//

/** What the computer and its disks are now. It reads each disk, which takes a while. */
export const probeComputer: ServiceMethod<Record<string, never>, InstallerProbe> = {
  service, method: "Probe", read: readProbe, timeoutMs: 120_000,
};

/** What Start would do with that disk. It writes nothing. */
export const planInstall: ServiceMethod<{ readonly disk: number }, InstallPlan> = {
  service, method: "Plan", read: answer => readPlan(fieldsOf(answer).plan), timeoutMs: 120_000,
};

/** The point of no return. It is sent once: what came of it is what `watchInstall` says. */
export const startInstall: ServiceMethod<{ readonly plan: string; readonly answers?: InstallAnswers }, void> = {
  service, method: "Start", read: () => {}, timeoutMs: Infinity,
};

const watchInstall: ServiceMethod<Record<string, never>, InstallState> = {
  service, method: "Watch", read: readState, isSubscription: true, timeoutMs: Infinity,
};

/** How long until it is asked again after the service was lost. */
const AGAIN_MS = 1000;

/** The installation as it is, and each change of it, asked for again for as long as it is followed.
 *  `onLost`: what was told may be so no longer. The service ends a watch with the state that a run ended
 *  in (not `followAlways`, which takes an end for a loss). */
export function followInstall(onState: (state: InstallState) => void, onLost: () => void): () => void {
  const over = new AbortController();
  let again: ReturnType<typeof setTimeout> | undefined;
  const ask = async () => {
    const result = await followService(watchInstall, {}, { signal: over.signal, onProgress: onState });
    if (over.signal.aborted) return;
    if (result.kind === "done") {
      onState(result.value);
      if (result.value.state === "installed" || result.value.state === "failed") return;
    }
    onLost();
    again = setTimeout(ask, AGAIN_MS);
  };
  void ask();
  return () => {
    over.abort();
    clearTimeout(again);
  };
}

export const restartComputer: ServiceMethod<{ readonly target: "system" | "firmware_settings" }, void> = {
  service, method: "Restart", read: () => {},
};
