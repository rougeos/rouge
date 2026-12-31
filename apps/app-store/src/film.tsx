// The film branch only: Software over its sample market, as its canvas entry shows it.
import { useMemo } from "react";
import { LiveDb, setDb } from "@rouge-kit/live-query";
import { fake, Fakes, quit, render, Window } from "@rouge-kit/react";
import { AppStore } from "./appStore.tsx";
import { sampleMarket } from "./sampleMarket.ts";
import { useMarket } from "./useMarket.ts";
import { useSampleMarket } from "./useSampleMarket.ts";
import { createStoreIndex } from "./useStoreIndex.ts";

const FILM = [
  fake(useMarket, () => useSampleMarket(useMemo(sampleMarket, []))),
];

const db = await LiveDb.open(":memory:");
createStoreIndex(db);
setDb(db);
render(
  <Window onClose={quit}>
    <Fakes fakes={FILM}><AppStore isAppWindow testID="software" /></Fakes>
  </Window>,
);
