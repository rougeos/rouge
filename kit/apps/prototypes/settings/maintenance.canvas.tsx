// Maintenance while the system is updated (T3233): every state of an update, in the Settings
// window, and one where a person goes through it. The approved page is in settings.canvas.tsx.
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { fake, Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Section } from "@rouge-kit/components";
import { useEffect, useState, type FC } from "react";
import { MaintenanceWindow } from "./maintenanceWindow.tsx";
import { UpdateStatusRow } from "./updateStatusRow.tsx";
import { COMPUTER, useSystem } from "./useSystem.ts";
import { UPDATES, useUpdates, type Ending, type UpdatePhase, type UpdatesController } from "./useUpdates.ts";

//
// Constants.
//

const GROUP = "Apps/Settings/Maintenance";
const W = 880, H = 600;
const CHECKED = new Date(2027, 0, 2, 9, 12);
const NOT_ADMINISTRATOR = fake(useSystem, () => ({ ...COMPUTER, isAdministrator: false }));

const ENDINGS: readonly { readonly caption: string; readonly phase: UpdatePhase }[] = [
  ...([
    ["Stopped by the person", "stopped"], ["The computer was turned off meanwhile", "turnedOff"], ["No connection to the server", "noConnection"],
    ["No room", "noRoom"], ["It could not be shown to come from us", "notVerified"], ["Signed with a key no longer accepted", "oldSignature"],
    ["A step in between is missing", "earlierMissing"], ["The computer has only just started", "justStarted"], ["Anything else", "unknown"],
  ] as const).map(([caption, ending]) => ({
    caption,
    phase: { kind: "ended", task: "download", ending, missingBytes: ending === "noRoom" ? 1_800_000_000 : undefined } as const,
  })),
  { caption: "A look that did not reach the server", phase: { kind: "ended", task: "check", ending: "noConnection", missingBytes: undefined } },
];

// What a try can end in, for the entry a person goes through.
const OUTCOMES = ["works", "turnedOff", "noConnection", "noRoom", "notVerified", "oldSignature", "earlierMissing", "justStarted", "unknown"] as const;

//
// Style.
//

const Grid = tiwi.view`
  flex
  flex-row
  flex-wrap
  gap-12
  w-[1808px]
`;

const Rows = tiwi.view`
  flex
  flex-row
  flex-wrap
  gap-6
  w-[1168px]
`;

const Labelled = tiwi.view`
  flex
  flex-col
  gap-1.5
`;

const Narrow = tiwi.view`
  flex
  flex-col
  gap-1.5
  w-[572px]
`;

const Caption = tiwi.text`
  text-xs
  font-semibold
  text-primary
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
  w-[880px]
`;

//
// Component.
//

interface Shown {
  readonly caption: string;
  readonly phase: UpdatePhase;
  readonly isOther?: boolean;
}

const Windows: FC<{ readonly shown: readonly Shown[] }> = props => {
  const { shown } = props;
  return (
    <Grid>
      {shown.map(({ caption, phase, isOther }, i) => {
        const updates = fake(useUpdates, () => ({ ...UPDATES, phase }));
        return (
          <Labelled key={caption}>
            <Caption>{caption}</Caption>
            <Fakes fakes={isOther ? [updates, NOT_ADMINISTRATOR] : [updates]}>
              <MaintenanceWindow width={W} height={H} testID={`maintenance-${i}`} />
            </Fakes>
          </Labelled>
        );
      })}
    </Grid>
  );
};

// A made-up update that goes by itself once pressed: look, newer, download, ready, restart, and back.
const TryIt: FC = () => {
  const k = useKnobs({ outcome: knob<(typeof OUTCOMES)[number]>("works", OUTCOMES), isAdministrator: true, hasLightErrors: false });
  const [versions, setVersions] = useState({ version: "1.4", previousVersion: "1.3", newVersion: "1.5" });
  const [phase, setPhase] = useState<UpdatePhase>({ kind: "idle", checkedAt: undefined });
  // With light errors, the first look and the first download do not reach the server.
  const [failed, setFailed] = useState<readonly string[]>([]);

  const fail = (task: "check" | "download", ending: Ending) =>
    setPhase({ kind: "ended", task, ending, missingBytes: ending === "noRoom" ? 1_800_000_000 : undefined });

  useEffect(() => {
    if (phase.kind !== "checking" && phase.kind !== "downloading" && phase.kind !== "preparing") {
      return undefined;
    }
    const timer = setTimeout(() => {
      const done = phase.kind === "downloading" ? phase.doneBytes ?? 0 : 0;
      const task = phase.kind === "checking" ? "check" : "download";
      if (k.hasLightErrors && !failed.includes(task) && (task === "check" || done > UPDATES.totalBytes / 3)) {
        setFailed([...failed, task]);
        fail(task, "noConnection");
      } else if (phase.kind === "checking") {
        setPhase({ kind: "available", missingBytes: undefined });
      } else if (phase.kind === "preparing") {
        setPhase({ kind: "ready" });
      } else if (k.outcome !== "works" && done > UPDATES.totalBytes / 3) {
        fail("download", k.outcome);
      } else if (done >= UPDATES.totalBytes) {
        setPhase({ kind: "preparing" });
      } else {
        setPhase({ kind: "downloading", doneBytes: Math.min(UPDATES.totalBytes, done + 100_000_000) });
      }
    }, phase.kind === "downloading" ? 250 : phase.kind === "checking" ? 1200 : 2500);
    return () => clearTimeout(timer);
  }, [phase, k.outcome, k.hasLightErrors, failed]);

  const download = () => {
    // What is known before anything is downloaded ends the try at once.
    if (k.outcome === "justStarted" || k.outcome === "noRoom") {
      fail("download", k.outcome);
    } else {
      setPhase({ kind: "downloading", doneBytes: 0 });
    }
  };
  const updates: UpdatesController = {
    ...UPDATES,
    ...versions,
    phase,
    onCheck: () => setPhase({ kind: "checking" }),
    onDownload: download,
    onStop: () => fail("download", "stopped"),
    onRestart: () => {
      if (phase.kind === "goingBack") {
        setVersions({ version: versions.previousVersion, previousVersion: "1.2", newVersion: versions.version });
        setPhase({ kind: "setAside", because: "wentBack" });
      } else {
        setVersions({ version: versions.newVersion, previousVersion: versions.version, newVersion: versions.newVersion });
        setPhase({ kind: "idle", checkedAt: CHECKED });
      }
    },
    onGoBack: () => setPhase({ kind: "goingBack" }),
    onStay: () => setPhase({ kind: "idle", checkedAt: CHECKED }),
    onInstallAgain: download,
  };

  return (
    <Labelled>
      <Caption>Press Check Now. The controls over the entry choose how it ends and who is signed in.</Caption>
      <Fakes fakes={[fake(useUpdates, () => updates), fake(useSystem, () => ({ ...COMPUTER, isAdministrator: k.isAdministrator }))]}>
        <MaintenanceWindow width={W} height={H} testID="maintenance-try" />
      </Fakes>
      <Note>Made up: nothing is downloaded or restarted. Restart… here goes straight to the next start; the desktop asks first. With light errors, the first look and the first download do not reach the server.</Note>
    </Labelled>
  );
};

//
// Entries.
//

const states = (title: string, shown: readonly Shown[], moving?: true) => entry(`Maintenance: ${title}`, () => <Windows shown={shown} />, {
  moving, group: GROUP, size: [shown.length > 1 ? 1856 : 928, Math.ceil(shown.length / 2) * (H + 60) + 30], padding: 24, background: "sunken",
});

export const UpToDate = states("up to date and looking", [
  { caption: "Up to date", phase: UPDATES.phase },
  { caption: "Never looked yet", phase: { kind: "idle", checkedAt: undefined } },
  { caption: "Looking", phase: { kind: "checking" } },
], true);

export const Newer = states("a newer version", [
  { caption: "A newer version", phase: { kind: "available", missingBytes: undefined } },
  { caption: "Not enough free space for it", phase: { kind: "available", missingBytes: 1_800_000_000 } },
]);

export const Downloading = states("downloading and ready", [
  { caption: "Downloading", phase: { kind: "downloading", doneBytes: 730_000_000 } },
  { caption: "Downloading, before how far is known", phase: { kind: "downloading", doneBytes: undefined } },
  { caption: "The part that cannot be stopped", phase: { kind: "preparing" } },
  { caption: "Ready", phase: { kind: "ready" } },
], true);

export const Endings = entry("Maintenance: how the last try ended", () => (
  <Rows>
    {ENDINGS.map(({ caption, phase }, i) => (
      <Narrow key={caption}>
        <Caption>{caption}</Caption>
        <Fakes fakes={[fake(useUpdates, () => ({ ...UPDATES, phase }))]}>
          <Section testID={`maintenance-ended-${i}`}>
            <UpdateStatusRow testID={`maintenance-ended-${i}-row`} />
          </Section>
        </Fakes>
      </Narrow>
    ))}
  </Rows>
), { group: GROUP, size: [1216, 620], padding: 24, background: "window" });

export const GoingBack = states("going back", [
  { caption: "An administrator", phase: UPDATES.phase },
  { caption: "Not an administrator: grayed, the pointer says who can", phase: UPDATES.phase, isOther: true },
  { caption: "Pressed: it waits for the restart", phase: { kind: "goingBack" } },
]);

export const SetAside = states("the newest set aside", [
  { caption: "This computer went back from it", phase: { kind: "setAside", because: "wentBack" } },
  { caption: "It did not start", phase: { kind: "setAside", because: "didNotStart" } },
  { caption: "Not an administrator", phase: { kind: "setAside", because: "wentBack" }, isOther: true },
]);

export const Damaged = states("the updater damaged", [
  { caption: "Nothing can be done here", phase: { kind: "broken" } },
]);

export const Try = entry("Maintenance: try it", () => <TryIt />, { group: GROUP, size: [928, 730], moving: true, padding: 24, background: "sunken" });
