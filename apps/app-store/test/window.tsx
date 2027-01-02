// The shipped window over the sample catalog, for window.py (T3035). Nothing here reads or changes
// an account or an app.
import { useMemo, useState } from "react";
import { fake, Fakes, quit, render, Window } from "@rouge-kit/react";
import { AppStore } from "../src/appStore.tsx";
import { sampleMarket } from "../src/sampleMarket.ts";
import { useMarket } from "../src/useMarket.ts";
import { useSampleMarket } from "../src/useSampleMarket.ts";

// With SOFTWARE_LIVE the sample stands for a catalog that can be read again, so that Reload has
// something to do (T3165): each reading is written to the app's error output.
function useWindowMarket() {
  const market = useSampleMarket(useMemo(sampleMarket, []));
  const [readings, setReadings] = useState(0);
  if (!process.env.SOFTWARE_LIVE) return market;
  const reload = () => {
    console.error(`software.reload ${readings + 1}`);
    setReadings(readings + 1);
  };
  const store = { reload, isLoading: false, isStale: false };
  return {
    ...market,
    live: { store, actions: { catalogs: {} }, total: market.apps?.length ?? 0, stateOf: () => "installed" as const, selectionFor: () => undefined, updates: {} },
  } as unknown as ReturnType<typeof useSampleMarket>;
}

render(
  <Fakes fakes={[fake(useMarket, useWindowMarket)]}>
    <Window onClose={quit}>
      <AppStore isAppWindow testID="software" />
    </Window>
  </Fakes>,
);
