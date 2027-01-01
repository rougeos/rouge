// The shipped window over the sample catalog, for window.py (T3035). Nothing here reads or changes
// an account or an app.
import { useMemo } from "react";
import { fake, Fakes, quit, render, Window } from "@rouge-kit/react";
import { AppStore } from "../src/appStore.tsx";
import { sampleMarket } from "../src/sampleMarket.ts";
import { useMarket } from "../src/useMarket.ts";
import { useSampleMarket } from "../src/useSampleMarket.ts";

render(
  <Fakes fakes={[fake(useMarket, () => useSampleMarket(useMemo(sampleMarket, [])))]}>
    <Window onClose={quit}>
      <AppStore isAppWindow testID="software" />
    </Window>
  </Fakes>,
);
