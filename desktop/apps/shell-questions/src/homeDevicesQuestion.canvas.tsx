// A sketch of the question whether any device on the network may connect to an app (T2910), over a
// plain desktop. The notice is the one that ships; the app is made up, and nothing is saved.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Button, Column, Preview } from "@rouge-kit/components";
import { approvedIconFakes, approvedIconFile } from "@rouge-kit/components/canvas-icons";
import { Fakes, fake } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { QuestionView } from "./questionFlow.ts";
import { QuestionNotice } from "./questionNotice.tsx";
import { useQuestionIcon } from "./useQuestionIcon.ts";

//
// Constants.
//

const VIEW: QuestionView = {
  question: {
    number: "1", kind: "alone", id: "org.example.MusicRoom", name: "Music Room", nameFrom: "source", source: "Flathub",
    maker: "confirmed", risks: [], isRunning: true, permissions: [{ word: "reached", isOn: false }],
  },
  isAsked: false,
  isSaid: true,
  reached: 0,
  isDefault: false,
  allowed: new Set(),
  isFailed: false,
  drawing: 0,
};

//
// Style.
//

const Screen = tiwi(Column)`
  w-[900px]
  h-[420px]
  items-end
  pt-10
  pe-3
  rounded-[16px]
  corner-continuous
  overflow-hidden
  bg-linear-to-br
  from-[#fdf3c4]
  via-[#f7c9d8]
  to-[#bfe3f7]
  dark:from-[#101820]
  dark:via-[#2a1f3d]
  dark:to-[#3b2418]
`;

//
// Component.
//

const Desk: FC = () => {
  const [isAsking, setIsAsking] = useState(true);
  const end = () => setIsAsking(false);
  return (
    <Screen role="none">
      {isAsking
        ? <QuestionNotice view={VIEW} onAnswer={end} onRefuse={end} onClose={end} />
        : <Button onPress={() => setIsAsking(true)}>Ask Again</Button>}
    </Screen>
  );
};

//
// Entries.
//

export const NetworkDevices = entry("Devices on your network", () => (
  <Preview>
    <Fakes fakes={[...approvedIconFakes(), fake(useQuestionIcon, () => ({ icon: approvedIconFile("Music") }))]}>
      <Desk />
    </Fakes>
  </Preview>
), { group: "Desktop/Questions", size: "content" });
