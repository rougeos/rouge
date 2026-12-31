// The question whether other devices at home may find an app and connect to it (T2910), over a plain
// desktop. The notice is the one that ships; the apps are made up, and nothing is saved.
import { useState, type FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { Button, Column, Preview, Row, SegmentedControl } from "@rouge-kit/components";
import { approvedIconFakes, approvedIconFile } from "@rouge-kit/components/canvas-icons";
import { Fakes, fake } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { QuestionView } from "./questionFlow.ts";
import { QuestionNotice } from "./questionNotice.tsx";
import { useQuestionIcon } from "./useQuestionIcon.ts";

//
// Types.
//

type Case = "plain" | "reason" | "risk" | "long";
type Words = "any" | "such";

interface Asked {
  readonly label: string;
  readonly name: string;
  readonly reason?: string;
  readonly risks: readonly string[];
}

//
// Constants.
//

const CASES: Readonly<Record<Case, Asked>> = {
  plain: { label: "Plain", name: "Music Room", risks: [] },
  reason: { label: "The app’s reason", name: "Music Room", reason: "So that your phone can play through this computer", risks: [] },
  risk: { label: "A risk", name: "Music Room", risks: ["maker-not-confirmed", "unknown-source"] },
  long: { label: "A long name", name: "The Extraordinary Living Room Music Player and Speaker Companion", reason: "So that your phone can play through this computer", risks: [] },
};
const CASE_ORDER = ["plain", "reason", "risk", "long"] as const;

// The line under the title: the one that is built, and the other that is offered.
const OTHER_LINE: Readonly<Record<Words, string | undefined>> = {
  any: undefined,
  such: "Such as a phone or a speaker on the same network. You can change this in Settings.",
};
const WORD_CHOICES: { value: Words; label: string }[] = [{ value: "any", label: "Any Device" }, { value: "such", label: "Such as a Phone" }];

const viewOf = ({ name, reason, risks }: Asked): QuestionView => ({
  question: {
    number: "1", kind: "alone", id: "org.example.MusicRoom", name, nameFrom: "source", source: "Flathub", maker: "confirmed",
    risks, isRunning: true, permissions: [{ word: "reached", isOn: false, reason }],
  },
  isAsked: false,
  isSaid: true,
  reached: 0,
  isDefault: false,
  allowed: new Set(),
  isFailed: false,
  drawing: 0,
});

//
// Props.
//

interface DeskProps {
  readonly asked: Asked;
  readonly words: Words;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-3
`;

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

const Controls = tiwi(Row)`
  flex-wrap
  items-center
  gap-4
`;

const Sheet = tiwi(Row)`
  flex-wrap
  items-start
  gap-6
  w-[800px]
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
`;

const Shown = tiwi(Column)`
  gap-2
`;

//
// Component.
//

const Desk: FC<DeskProps> = props => {
  const { asked, words } = props;
  const [isAsking, setIsAsking] = useState(true);
  const end = () => setIsAsking(false);
  return (
    <Screen role="none">
      {isAsking
        ? <QuestionNotice view={viewOf(asked)} line={OTHER_LINE[words]} onAnswer={end} onRefuse={end} onClose={end} />
        : <Button onPress={() => setIsAsking(true)}>Ask Again</Button>}
    </Screen>
  );
};

//
// Entries.
//

export const HomeDevices = entry("Devices at home", () => {
  const k = useKnobs({ case: knob<Case>("plain", CASE_ORDER), words: knob<Words>("any", ["any", "such"]) });
  return (
    <Preview>
      <Fakes fakes={[...approvedIconFakes(), fake(useQuestionIcon, () => ({ icon: approvedIconFile("Music") }))]}>
        <Page>
          <Desk key={`${k.case} ${k.words}`} asked={CASES[k.case]} words={k.words} />
          <Controls role="none">
            <SegmentedControl label="Case" size="small" options={CASE_ORDER.map(c => ({ value: c, label: CASES[c].label }))} value={k.case} onChange={v => setKnobs({ case: v })} />
            <SegmentedControl label="Words" size="small" options={WORD_CHOICES} value={k.words} onChange={v => setKnobs({ words: v })} />
          </Controls>
        </Page>
      </Fakes>
    </Preview>
  );
}, { group: "Desktop/Questions", size: "content" });

export const HomeDevicesCases = entry("Devices at home: every case", () => (
  <Preview>
    <Fakes fakes={[...approvedIconFakes(), fake(useQuestionIcon, () => ({ icon: approvedIconFile("Music") }))]}>
      <Sheet role="none">
        {CASE_ORDER.map(c => (
          <Shown key={c} role="none">
            <Caption>{CASES[c].label}</Caption>
            <QuestionNotice view={viewOf(CASES[c])} onAnswer={() => {}} onRefuse={() => {}} onClose={() => {}} />
          </Shown>
        ))}
      </Sheet>
    </Fakes>
  </Preview>
), { group: "Desktop/Questions", size: "content" });
