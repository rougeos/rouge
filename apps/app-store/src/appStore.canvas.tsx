import { useMemo } from "react";
import { entry } from "@rouge-kit/canvas";
import { fake, Fakes, type Fake } from "@rouge-kit/react";
import { AppStore } from "./appStore.tsx";
import { useCatalog } from "./useCatalog.ts";
import { useSampleMarket } from "./useSampleMarket.ts";
import { useMarket } from "./useMarket.ts";
import { sampleMarket } from "./sampleMarket.ts";

//
// Constants.
//

const SETTINGS = { group: "Apps/Software", size: [1072, 772], padding: 24, background: "sunken" } as const;
const COMPACT = { ...SETTINGS, size: [688, 408] } as const;
const SAMPLE = fake(useMarket, () => useSampleMarket());
export const MANY: readonly Fake[] = [fake(useMarket, () => useSampleMarket(useMemo(sampleMarket, [])))];
const AUTOMATIC: readonly Fake[] = [fake(useMarket, () => useSampleMarket(useMemo(() => {
  const market = sampleMarket();
  const app = "org.example.Tally";
  market.initial["org.example.Paperplane"] = "installed";
  market.initial[app] = "new";
  return { ...market, automatic: { app, downloadPercent: 42, needsRestart: true } };
}, [])))];
const FIRST: readonly Fake[] = [SAMPLE, fake(useCatalog, () => ({ apps: undefined }))];
const EMPTY: readonly Fake[] = [SAMPLE, fake(useCatalog, () => ({ apps: [] }))];

//
// Entries.
//

export const Catalog = entry("App catalog", () => (
  <Fakes fakes={MANY}><AppStore testID="appStore" /></Fakes>
), SETTINGS);

export const Narrow = entry("Narrow app catalog", () => (
  <Fakes fakes={MANY}><AppStore width={640} height={360} testID="appStore-narrow" /></Fakes>
), COMPACT);

export const Product = entry("Featured app", () => (
  <Fakes fakes={MANY}><AppStore defaultItem="org.example.StarAtlas" testID="appStore-product" /></Fakes>
), SETTINGS);

export const Small = entry("Narrow featured app", () => (
  <Fakes fakes={MANY}><AppStore width={640} height={360} defaultItem="org.example.StarAtlas" testID="appStore-small" /></Fakes>
), COMPACT);

export const Large = entry("Large app catalog", () => (
  <Fakes fakes={MANY}><AppStore defaultQuery="audio" testID="appStore-many" /></Fakes>
), SETTINGS);

export const Library = entry("Library", () => (
  <Fakes fakes={MANY}><AppStore defaultSection="library" testID="appStore-library" /></Fakes>
), SETTINGS);

export const Updates = entry("Updates", () => (
  <Fakes fakes={MANY}><AppStore defaultSection="updates" testID="appStore-updates" /></Fakes>
), SETTINGS);

export const Automatic = entry("Automatic update", () => (
  <Fakes fakes={AUTOMATIC}><AppStore defaultSection="updates" testID="appStore-automatic" /></Fakes>
), { ...SETTINGS, moving: true });

export const Refused = entry("Install refused", () => (
  <Fakes fakes={MANY}><AppStore defaultItem="org.example.Flicker" testID="appStore-refused" /></Fakes>
), SETTINGS);

export const Education = entry("Education", () => (
  <Fakes fakes={MANY}><AppStore defaultSection="learn" testID="appStore-education" /></Fakes>
), SETTINGS);

export const Audio = entry("Staged update", () => (
  <Fakes fakes={MANY}><AppStore defaultItem="org.example.Waveform" testID="appStore-ready" /></Fakes>
), SETTINGS);

export const Collection = entry("Music collection", () => (
  <Fakes fakes={MANY}><AppStore defaultSection="sound" testID="appStore-collection" /></Fakes>
), SETTINGS);

export const FirstRun = entry("Waiting for the first catalog", () => (
  <Fakes fakes={FIRST}><AppStore testID="appStore-first" /></Fakes>
), { ...SETTINGS, moving: true });

export const NoMatches = entry("No matches", () => (
  <Fakes fakes={MANY}><AppStore defaultQuery="abcdef" testID="appStore-nothing" /></Fakes>
), SETTINGS);

export const Empty = entry("Empty app catalog", () => (
  <Fakes fakes={EMPTY}><AppStore testID="appStore-empty" /></Fakes>
), SETTINGS);
