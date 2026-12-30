// The dialog of an app that closed before it showed a window (T2794), over a plain desktop. The dialog
// is the one that ships; the app is made up.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Button, Column, Preview } from "@rouge-kit/components";
import { approvedIconFakes, approvedIconFile } from "@rouge-kit/components/canvas-icons";
import { Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { StartFailCard } from "./startFailCard.tsx";
import type { StartFailQuestion } from "./useStartFailQuestion.ts";

//
// Constants.
//

const FAILED: StartFailQuestion = { number: "1", appName: "Block World", icon: approvedIconFile("Files"), reached: 0 };

//
// Style.
//

const Screen = tiwi(Column)`
  w-[520px]
  h-[320px]
  items-center
  justify-center
  rounded-[16px]
  corner-continuous
  overflow-hidden
  bg-linear-to-br
  from-[#3d4a5c]
  via-[#5b4a6b]
  to-[#8a6a52]
`;

//
// Component.
//

const Desk: FC = () => {
  const [isUp, setIsUp] = useState(true);
  const close = () => setIsUp(false);

  return (
    <Screen role="none">
      <Fakes fakes={approvedIconFakes()}>
        {isUp ? <StartFailCard question={FAILED} onTryAgain={close} onClose={close} onMove={() => {}} /> : <Button onPress={() => setIsUp(true)}>Fail Again</Button>}
      </Fakes>
    </Screen>
  );
};

//
// Entries.
//

export const AppThatCouldNotOpen = entry("App that could not open", () => (
  <Preview>
    <Desk />
  </Preview>
), { group: "Desktop/Questions", size: "content" });
