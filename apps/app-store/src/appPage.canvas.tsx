// The page of one app, designed anew (T3124): the whole Software window over a sample catalog.
import { useMemo } from "react";
import { entry, knob, useKnobs } from "@rouge-kit/canvas";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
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
const FAILING: readonly Fake[] = [fake(useMarket, () => useSampleMarket(useMemo(() => samplePages(true), [])))];
const KINDS = { "Discover": undefined, "Much": MUCH, "Little": LITTLE, "Long names": LONG, "With an update": UPDATED } as const;

//
// Entries.
//

export const TryIt = entry("App page: Try it", () => {
  const { start, fails } = useKnobs({
    start: knob("Discover", Object.keys(KINDS) as (keyof typeof KINDS)[]),
    fails: knob(false),
  });
  return (
    <Fakes key={`${start} ${fails}`} fakes={fails ? FAILING : PAGES}>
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
