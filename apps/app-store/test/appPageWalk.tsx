// Software over the sample pages, for the one walk of the redesigned page (T3124).
import { useMemo } from "react";
import { fake, Fakes, quit, render, Window } from "@rouge-kit/react";
import { AppStore } from "../src/appStore.tsx";
import { samplePages } from "../src/samplePages.ts";
import { useMarket } from "../src/useMarket.ts";
import { useSampleMarket } from "../src/useSampleMarket.ts";

const how = process.env.WALK_INSTALLS;

render(
  <Fakes fakes={[fake(useMarket, () => useSampleMarket(useMemo(() => samplePages({ failsOnce: how === "fail", isOffline: how === "offline" }), [])))]}>
    <Window onClose={quit}>
      <AppStore isAppWindow testID="software" />
    </Window>
  </Fakes>,
);
