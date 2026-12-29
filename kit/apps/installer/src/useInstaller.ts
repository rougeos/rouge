// The installer's controller (kit/docs/app-structure.md): what the service says, and the calls that a page
// makes. Three rules of safety are here:
//
// - The program joins what runs: the first thing it asks is how the installation stands (Watch), so that
//   one that was started again in the middle shows it and starts nothing.
// - Start is sent once, for the plan that the last question showed, and only if the disks are still as
//   they were when that disk was chosen. Otherwise the choice is asked again.
// - A Start whose end was not seen (or Busy) may never begin: with the service answering and nothing run
//   for a while, the choice of a disk is asked again. One that begins late is followed as any run.
// - With the service lost, nothing is said of how the installation ended, or whether it began.
import { useEffect, useRef, useState } from "react";
import { controller, log } from "@rouge-kit/react";
import { callService } from "@rouge-kit/system";
import {
  followInstall, planInstall, probeComputer, restartComputer, startInstall,
  type InstallAnswers, type InstallerDisk, type InstallerNote, type InstallerProbe, type InstallPlan, type InstallState,
} from "@rouge-kit/system/installer";

//
// Types.
//

export type InstallerPage =
  /** Nothing is known yet. */
  | { readonly is: "looking" }
  /** The service does not answer. */
  | { readonly is: "lost" }
  | { readonly is: "refused"; readonly note: InstallerNote; readonly shouldStartWindows: boolean }
  | { readonly is: "disks"; readonly disks: readonly InstallerDisk[]; readonly hasChanged: boolean; readonly note: InstallerNote | undefined; readonly shouldStartWindows: boolean }
  /** That disk needs something first that these pages cannot do yet. */
  | { readonly is: "blocked" }
  | { readonly is: "confirm"; readonly plan: InstallPlan; readonly isStarting: boolean }
  | { readonly is: "running"; readonly state: InstallState }
  | { readonly is: "ended"; readonly state: InstallState };

export interface InstallerController {
  readonly page: InstallerPage;
  /** The disk whose plan is being made. */
  readonly choosing: number | undefined;
  readonly choose: (disk: number) => void;
  readonly back: () => void;
  readonly start: (answers: InstallAnswers) => void;
  readonly restart: (target: "system" | "firmware_settings") => void;
}

//
// Constants.
//

/** How often the disks are looked at again while one is being chosen. */
const PROBE_MS = 3000;
/** How long a Start that may not have been taken is waited for, with the service answering. */
const UNSURE_MS = 10_000;

/** A Start of which nothing came, in the words that the service has for one. */
const NOT_STARTED: InstallerNote = { code: "start", names: {}, sentence: "The installation could not be started." };

//
// Helpers.
//

/** What is the same as long as the person's choice of a disk stands. */
const sameAs = (disks: readonly InstallerDisk[]) => JSON.stringify(disks.map(d => [d.id, d.verdict, d.sizeBytes, d.model, d.serial, d.holds]));

//
// Controller.
//

export const useInstaller = controller(function useInstaller(): InstallerController {
  const [state, setState] = useState<InstallState>();
  const [isLost, setIsLost] = useState(false);
  const [probe, setProbe] = useState<InstallerProbe>();
  const [chosen, setChosen] = useState<{ readonly plan: InstallPlan; readonly disks: string }>();
  const [isBlocked, setIsBlocked] = useState(false);
  const [hasChanged, setHasChanged] = useState(false);
  const [note, setNote] = useState<InstallerNote>();
  const [choosing, setChoosing] = useState<number>();
  const [isStarting, setIsStarting] = useState(false);
  const starting = useRef(false);
  /** A Start went out, and whether the service has it is not known. */
  const [isUnsure, setIsUnsure] = useState(false);

  useEffect(() => followInstall(next => {
    setState(next);
    setIsLost(false);
  }, () => setIsLost(true)), []);

  // Only while nothing runs or has run.
  const isChoosing = !isLost && state?.state === "idle";
  useEffect(() => {
    if (!isChoosing) {
      return;
    }
    let isOver = false;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const look = async () => {
      const result = await callService(probeComputer, {});
      if (isOver) {
        return;
      }
      if (result.kind === "done") {
        setProbe(result.value);
      } else {
        log(`[installer] Probe: ${result.kind}`);
        setProbe(undefined);
      }
      timer = setTimeout(look, PROBE_MS);
    };
    void look();
    return () => {
      isOver = true;
      clearTimeout(timer);
    };
  }, [isChoosing]);

  const disks = probe && sameAs(probe.disks);
  const isStale = chosen !== undefined && !isStarting && disks !== undefined && disks !== chosen.disks;
  useEffect(() => {
    if (isStale) {
      setChosen(undefined);
      setHasChanged(true);
    }
  }, [isStale]);

  const isWaiting = isUnsure && !isLost && state?.state === "idle";
  useEffect(() => {
    if (!isWaiting) {
      return;
    }
    const timer = setTimeout(() => {
      log("[installer] Start: nothing runs");
      starting.current = false;
      setIsStarting(false);
      setIsUnsure(false);
      setChosen(undefined);
      setHasChanged(true);
      setNote(NOT_STARTED);
    }, UNSURE_MS);
    return () => clearTimeout(timer);
  }, [isWaiting]);

  const back = () => {
    setChosen(undefined);
    setIsBlocked(false);
    setHasChanged(false);
    setNote(undefined);
  };

  const choose = async (disk: number) => {
    if (!probe || choosing !== undefined) {
      return;
    }
    back();
    setChoosing(disk);
    const result = await callService(planInstall, { disk });
    setChoosing(undefined);
    if (result.kind === "done") {
      if (result.value.windows.length > 0) {
        setIsBlocked(true);
      } else {
        setChosen({ plan: result.value, disks: sameAs(probe.disks) });
      }
    } else {
      log(`[installer] Plan: ${result.kind === "failed" ? result.error : result.kind}`);
      setHasChanged(true);
    }
  };

  const start = async (answers: InstallAnswers) => {
    if (!chosen || starting.current) {
      return;
    }
    starting.current = true;
    setIsStarting(true);
    const over = () => {
      starting.current = false;
      setIsStarting(false);
    };
    const now = await callService(probeComputer, {});
    if (now.kind !== "done" || sameAs(now.value.disks) !== chosen.disks) {
      setProbe(now.kind === "done" ? now.value : undefined);
      setChosen(undefined);
      setHasChanged(true);
      return over();
    }
    const result = await callService(startInstall, { plan: chosen.plan.plan, answers });
    if (result.kind === "unknown" || result.kind === "notSent") {
      log(`[installer] Start: ${result.kind}, ${result.reason}`);
    }
    if (result.kind === "failed" && !result.error.endsWith(".Busy")) {
      log(`[installer] Start: ${result.error}`);
      setChosen(undefined);
      setHasChanged(true);
      setNote(result.parameters.note as InstallerNote | undefined);
      return over();
    }
    // Done, busy, or not known: what runs is what Watch says. The question stays up until it does, and
    // is not asked again meanwhile; a call that never left may be pressed again.
    if (result.kind === "notSent") {
      over();
    } else if (result.kind !== "done") {
      setIsUnsure(true);
    }
  };

  const restart = (target: "system" | "firmware_settings") => {
    void callService(restartComputer, { target }).then(result => {
      if (result.kind !== "done") {
        log(`[installer] Restart: ${result.kind === "failed" ? result.error : result.kind}`);
      }
    });
  };

  const page = ((): InstallerPage => {
    if (isLost) {
      return { is: "lost" };
    }
    if (!state) {
      return { is: "looking" };
    }
    if (state.state === "running") {
      return { is: "running", state };
    }
    if (state.state !== "idle") {
      return { is: "ended", state };
    }
    if (!probe) {
      return { is: "looking" };
    }
    const { refusal, shouldStartWindows } = probe.computer;
    if (refusal) {
      return { is: "refused", note: refusal, shouldStartWindows };
    }
    if (isBlocked) {
      return { is: "blocked" };
    }
    if (chosen) {
      return { is: "confirm", plan: chosen.plan, isStarting };
    }
    return { is: "disks", disks: probe.disks, hasChanged, note, shouldStartWindows };
  })();

  return { page, choosing, choose: disk => void choose(disk), back, start: answers => void start(answers), restart };
});
