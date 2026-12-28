// The bar and the column as the desktop's program has them, over a made-up Wi-Fi: one network that asks
// for its password, and is joined with whatever was typed (apps/shell-controls/test/wifi_question_stays.py,
// T2389). The service itself is at a fixed place of the system, where a check cannot stand in for it.
// With WIFI_QUESTION_LATE it asks 50 ms after the choice: "with" the menu's going, which waits for it, or
// "after" it.
import { useState } from "react";
import { Fakes, fake, Part, render, usePassword } from "@rouge-kit/react";
import { ControlCenter } from "@rouge-kit/shell-controls";
import { useWifi, type WifiController, type WifiRefusal } from "@rouge-kit/shell-controls/useWifi";
import { MenuBar } from "@rouge-kit/shell-menubar";

//
// Constants.
//

const NETWORK = {
  key: "password:53747564696f", name: { text: "Studio", bytes: "53747564696f" }, security: "password" as const, bars: 3 as const,
  savedId: undefined, hasWrongPassword: false, isJoined: false, isGone: false,
};

const LATE = process.env.WIFI_QUESTION_LATE;

//
// Fake.
//

function useAsking(): WifiController {
  const password = usePassword();
  const [opening, setOpening] = useState(0);
  const [isAsked, setIsAsked] = useState(false);
  const [isJoined, setIsJoined] = useState(false);
  const [refusal, setRefusal] = useState<WifiRefusal | undefined>(undefined);
  const ask = () => {
    password.clear();
    setIsJoined(false);
    setRefusal(undefined);
    setOpening((before) => before + 1);
    setIsAsked(true);
  };
  const askLate = () => {
    if (LATE === "after") return void setTimeout(ask, 50);
    const from = Date.now();
    while (Date.now() - from < 50);
    ask();
  };
  const answer = () => {
    if (password.isEmpty) return setRefusal("empty");
    setIsAsked(false);
    setIsJoined(true);
  };

  return {
    shown: isJoined ? { kind: "joined", name: NETWORK.name.text, bars: NETWORK.bars, internet: "usual" } : { kind: "notJoined" },
    isOn: true, rows: [NETWORK], isBusy: false, failure: undefined, setOn: () => undefined,
    join: LATE ? askLate : ask,
    question: isAsked
      ? { opening, name: NETWORK.name.text, password, isJoining: false, refusal, join: answer, cancel: () => setIsAsked(false) }
      : undefined,
  };
}

render(
  <Fakes fakes={[fake(useWifi, useAsking)]}>
    <Part name="menu-bar"><MenuBar /></Part>
    <Part name="control-center"><ControlCenter /></Part>
  </Fakes>,
);
