// A design for the owner, over sample data: Open where Install stood (T3034), and Check for
// Updates (T2982). Nothing here starts an app or asks a source.
import { createContext, useContext, useEffect, useRef, useState, type FC, type ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { AppStore } from "./appStore.tsx";
import { sampleMarket } from "./sampleMarket.ts";
import type { Examples } from "./useMarket.ts";
import { useMarket } from "./useMarket.ts";
import { useOpenApp, type OpenAppController } from "./useOpenApp.ts";
import { useSampleMarket } from "./useSampleMarket.ts";
import { useUpdateCheck, type UpdateCheckController } from "./useUpdateCheck.ts";

//
// Constants.
//

const SETTINGS = { group: "Apps/Software", size: [1072, 772], padding: 24, background: "sunken", moving: true } as const;

// A tool that runs from the Terminal takes the place of one sample app.
const TOOL = "org.example.FieldNotes";

function designMarket(states: Examples["initial"]): Examples {
  const market = sampleMarket();
  const items = market.items.map(app => app.id === TOOL
    ? { ...app, name: "Folder Sync", publisher: "Northlight", summary: "Keeps two folders the same, from the Terminal", description: "A command for the Terminal that keeps two folders the same." }
    : app);
  return { ...market, items, initial: states, recent: [] };
}

const FRESH = designMarket({});
const UPDATE = designMarket({ "org.example.Paperplane": "new", "org.example.Waveform": "ready" });
const INSTALLED = designMarket({
  "org.example.Tally": "installed", "org.example.Waveform": "ready", "org.example.Paperplane": "new",
  [TOOL]: "installed", "org.example.Margin": "installed",
});
const QUIET = designMarket({ "org.example.Tally": "installed", "org.example.Paperplane": "installed" });

// An app that a check has found a new version of, for the sample market.
const Arrival = createContext<{ readonly id?: string; readonly arrive: (id: string) => void }>({ arrive: () => {} });

// What each press of Open comes to, in turn; the last one stays.
function openFake(outcomes: readonly OpenAppController["status"][]): Fake {
  return fake(useOpenApp, id => {
    const [status, setStatus] = useState<OpenAppController["status"]>("idle");
    const presses = useRef(0);
    const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
    useEffect(() => () => clearTimeout(timer.current), []);
    const open = () => {
      const outcome = outcomes[Math.min(presses.current++, outcomes.length - 1)]!;
      setStatus("opening");
      timer.current = setTimeout(() => setStatus(outcome), 900);
    };
    return { availability: id === TOOL ? "noWindow" : "open", status, open };
  });
}

// What each press of Check for Updates comes to, in turn; the last one stays.
function checkFake(outcomes: readonly UpdateCheckController["status"][]): Fake {
  return fake(useUpdateCheck, () => {
    const { arrive } = useContext(Arrival);
    const [status, setStatus] = useState<UpdateCheckController["status"]>("idle");
    const [checkedAt, setCheckedAt] = useState(() => new Date().setHours(9, 12, 0, 0));
    const presses = useRef(0);
    const timer = useRef<ReturnType<typeof setTimeout>>(undefined);
    useEffect(() => () => clearTimeout(timer.current), []);
    const check = () => {
      const outcome = outcomes[Math.min(presses.current++, outcomes.length - 1)]!;
      // The sources are not asked again so soon, and the answer is there at once.
      if (outcome === "recent") {
        setStatus(outcome);
        return;
      }
      setStatus("checking");
      timer.current = setTimeout(() => {
        setStatus(outcome);
        if (outcome === "current" || outcome === "found") setCheckedAt(Date.now());
        if (outcome === "found") arrive("org.example.Paperplane");
      }, 2000);
    };
    return { status, checkedAt, check };
  });
}

function marketFake(sample: Examples): Fake {
  return fake(useMarket, () => useSampleMarket(sample, useContext(Arrival).id));
}

const OPENS = [openFake(["idle"])];
const TROUBLE = [openFake(["failed", "unanswered", "idle"])];

const INSTALL: readonly Fake[] = [marketFake(FRESH), ...OPENS];
const UPDATE_READY: readonly Fake[] = [marketFake(UPDATE), ...OPENS];
const FAILS: readonly Fake[] = [marketFake(INSTALLED), ...TROUBLE];
const NO_WINDOW: readonly Fake[] = [marketFake(INSTALLED), ...OPENS];
const FOUND: readonly Fake[] = [marketFake(QUIET), ...OPENS, checkFake(["found"])];
const CURRENT: readonly Fake[] = [marketFake(QUIET), ...OPENS, checkFake(["current", "recent"])];
const OFFLINE: readonly Fake[] = [marketFake(QUIET), ...OPENS, checkFake(["offline", "unreachable", "current"])];

//
// Props.
//

interface DesignProps {
  readonly fakes: readonly Fake[];
  readonly children: ReactNode;
}

//
// Component.
//

const Design: FC<DesignProps> = props => {
  const { fakes, children } = props;
  const [id, arrive] = useState<string>();
  return (
    <Arrival.Provider value={{ id, arrive }}>
      <Fakes fakes={fakes}>{children}</Fakes>
    </Arrival.Provider>
  );
};

//
// Entries.
//

export const Install = entry("Open after install", () => (
  <Design fakes={INSTALL}><AppStore defaultItem="org.example.StarAtlas" testID="open-install" /></Design>
), SETTINGS);

export const WithUpdate = entry("Open with an update ready", () => (
  <Design fakes={UPDATE_READY}><AppStore defaultItem="org.example.Paperplane" testID="open-update" /></Design>
), SETTINGS);

export const Fails = entry("Open that fails", () => (
  <Design fakes={FAILS}><AppStore defaultItem="org.example.Tally" testID="open-fails" /></Design>
), SETTINGS);

export const NoWindow = entry("Installed app with no window", () => (
  <Design fakes={NO_WINDOW}><AppStore defaultItem={TOOL} testID="open-none" /></Design>
), SETTINGS);

export const Library = entry("Library with Open", () => (
  <Design fakes={FAILS}><AppStore defaultSection="library" testID="open-library" /></Design>
), SETTINGS);

export const Found = entry("Check for updates: one found", () => (
  <Design fakes={FOUND}><AppStore defaultSection="updates" testID="check-found" /></Design>
), SETTINGS);

export const Current = entry("Check for updates: up to date", () => (
  <Design fakes={CURRENT}><AppStore defaultSection="updates" testID="check-current" /></Design>
), SETTINGS);

export const Offline = entry("Check for updates: no network", () => (
  <Design fakes={OFFLINE}><AppStore defaultSection="updates" testID="check-offline" /></Design>
), SETTINGS);
