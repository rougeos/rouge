// The shipped window over the sample catalog, for window.py (T3035). Nothing here reads or changes
// an account or an app: Open and Check for Updates (T3034) say that they could not.
import { useMemo, useState } from "react";
import { fake, Fakes, quit, render, Window } from "@rouge-kit/react";
import { AppStore } from "../src/appStore.tsx";
import { sampleMarket } from "../src/sampleMarket.ts";
import { useMarket } from "../src/useMarket.ts";
import { useOpenApp } from "../src/useOpenApp.ts";
import { useSampleMarket } from "../src/useSampleMarket.ts";
import { useUpdateCheck } from "../src/useUpdateCheck.ts";

const FAKES = [
  fake(useMarket, () => useSampleMarket(useMemo(sampleMarket, []))),
  fake(useOpenApp, () => {
    const [isAsked, setAsked] = useState(false);
    return { availability: "open", status: isAsked ? "failed" : "idle", open: () => setAsked(true) };
  }),
  fake(useUpdateCheck, () => {
    const [isAsked, setAsked] = useState(false);
    return { status: isAsked ? "offline" : "idle", checkedAt: undefined, check: () => setAsked(true) };
  }),
];

render(
  <Fakes fakes={FAKES}>
    <Window onClose={quit}>
      <AppStore isAppWindow testID="software" />
    </Window>
  </Fakes>,
);
