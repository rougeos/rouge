// The page of one app, designed anew (T3124): the whole Software window over a sample catalog.
import { useMemo } from "react";
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { Column } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { AppHeader, type AppHeaderProps } from "./appHeader.tsx";
import { AppStore } from "./appStore.tsx";
import { LITTLE, LONG, MUCH, samplePages, UPDATED } from "./samplePages.ts";
import { useMarket } from "./useMarket.ts";
import { useSampleMarket } from "./useSampleMarket.ts";

//
// Constants.
//

const SETTINGS = { group: "Apps/Software", size: [1072, 772], padding: 24, background: "sunken" } as const;
const SMALL = { ...SETTINGS, size: [688, 408] } as const;
const PAGES: readonly Fake[] = [fake(useMarket, () => useSampleMarket(useMemo(samplePages, [])))];
const FAILING: readonly Fake[] = [fake(useMarket, () => useSampleMarket(useMemo(() => samplePages({ failsOnce: true }), [])))];
const OFFLINE: readonly Fake[] = [fake(useMarket, () => useSampleMarket(useMemo(() => samplePages({ isOffline: true }), [])))];
const KINDS = { "Discover": undefined, "Much": MUCH, "Little": LITTLE, "Long names": LONG, "With an update": UPDATED } as const;
const INSTALLS = { "Work": PAGES, "Fail once": FAILING, "Offline": OFFLINE } as const;
const STATES: readonly Partial<AppHeaderProps>[] = [
  {},
  { stage: "waiting" },
  { stage: "downloading", percent: 45 },
  { stage: "installing" },
  { hasFailed: true },
  { isOffline: true },
  { state: "installed" },
  { state: "new" },
  { state: "new", hasFailed: true },
  { state: "ready" },
  { stage: "removing" },
];

//
// Style.
//

const Sheet = tiwi(Column)`
  w-full
  gap-section
  p-6
  rounded-xl
  corner-continuous
  bg-surface-1
`;

//
// Entries.
//

export const TryIt = entry("App page: Try it", () => {
  const { start, installs } = useKnobs({
    start: knob("Discover", Object.keys(KINDS) as (keyof typeof KINDS)[]),
    installs: knob("Work", Object.keys(INSTALLS) as (keyof typeof INSTALLS)[]),
  });
  return (
    <Fakes key={`${start} ${installs}`} fakes={INSTALLS[installs]}>
      <AppStore defaultItem={KINDS[start]} testID="app-page-try" />
    </Fakes>
  );
}, { ...SETTINGS, moving: true });

export const Much = entry("App page: an app with much", () => (
  <Fakes fakes={PAGES}><AppStore defaultItem={MUCH} testID="app-page-much" /></Fakes>
), SETTINGS);

export const Little = entry("App page: an app with little", () => (
  <Fakes fakes={PAGES}><AppStore defaultItem={LITTLE} testID="app-page-little" /></Fakes>
), SETTINGS);

export const Updated = entry("App page: installed, with an update", () => (
  <Fakes fakes={PAGES}><AppStore defaultItem={UPDATED} testID="app-page-updated" /></Fakes>
), SETTINGS);

export const Small = entry("App page: a small window", () => (
  <Fakes fakes={PAGES}><AppStore width={640} height={360} defaultItem={MUCH} testID="app-page-small" /></Fakes>
), SMALL);

export const States = entry("App page: every state of its buttons", () => {
  const app = samplePages().items.find(item => item.id === MUCH)!;
  return (
    <Sheet>
      {STATES.map((now, i) => (
        <AppHeader key={i} app={app} state={now.state} stage={now.stage} percent={now.percent} hasFailed={!!now.hasFailed}
          isOffline={!!now.isOffline} isCompact={false} onPublisher={() => {}} onChange={() => {}} />
      ))}
    </Sheet>
  );
}, { ...SETTINGS, size: [820, 1290], moving: true });
