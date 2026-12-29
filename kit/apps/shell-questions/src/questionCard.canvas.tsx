// The dialog of an app's first start (T1734) over a plain desktop, for its words to be chosen
// (T2540). The dialog is the one that ships; the app and what it asks for are made up, and nothing
// is saved.
import { useState, type FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { Button, Column, Preview, Row, SegmentedControl } from "@rouge-kit/components";
import { approvedIconFakes, approvedIconFile } from "@rouge-kit/components/canvas-icons";
import { Fakes, fake } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { QuestionCard, type QuestionWords } from "./questionCard.tsx";
import type { QuestionView } from "./questionFlow.ts";
import { useQuestionIcon } from "./useQuestionIcon.ts";

//
// Types.
//

type Words = "today" | "one" | "two" | "three";
type Behind = "bright" | "dark";

//
// Constants.
//

const WORDS: Readonly<Record<Words, QuestionWords | undefined>> = {
  today: undefined,
  one: { title: "Open This App?", heading: "This app asks for permission to:", line: undefined },
  two: { title: "Choose This App’s Permissions", heading: "Allow this app to:", line: undefined },
  three: { title: "App Permissions", heading: undefined, line: "Choose what this app is allowed to do." },
};
const WORD_CHOICES: { value: Words; label: string }[] = [
  { value: "today", label: "As Today" },
  { value: "one", label: "1" },
  { value: "two", label: "2" },
  { value: "three", label: "3" },
];
const BEHIND_CHOICES: { value: Behind; label: string }[] = [
  { value: "bright", label: "Bright Wallpaper" },
  { value: "dark", label: "Dark Wallpaper" },
];

const ALLOWED = ["files", "camera", "notifications"];
const VIEW: QuestionView = {
  question: {
    number: "1",
    kind: "first",
    id: "Photos",
    name: "Photos",
    nameFrom: "source",
    source: "Flathub",
    maker: "confirmed",
    publisher: "example.org",
    risks: [],
    isRunning: false,
    permissions: [
      { word: "files", isOn: true },
      { word: "camera", isOn: true, reason: "To take pictures for your albums" },
      { word: "notifications", isOn: true },
    ],
  },
  isAsked: false,
  isSaid: false,
  reached: 0,
  isDefault: true,
  allowed: new Set(ALLOWED),
  isFailed: false,
  drawing: 0,
};

//
// Props.
//

interface DeskProps {
  readonly words: Words;
  readonly behind: Behind;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-3
`;

const Screen = tiwi(Column)`
  w-[1280px]
  h-[800px]
  items-center
  justify-center
  rounded-[16px]
  corner-continuous
  overflow-hidden
  bg-linear-to-br

  ${{
    bright: `
      from-[#fdf3c4]
      via-[#f7c9d8]
      to-[#bfe3f7]
    `,
    dark: `
      from-[#101820]
      via-[#2a1f3d]
      to-[#3b2418]
    `,
  }}
`;

const Controls = tiwi(Row)`
  flex-wrap
  items-center
  gap-4
`;

//
// Component.
//

const Desk: FC<DeskProps> = props => {
  const { words, behind } = props;
  const [isAsking, setIsAsking] = useState(true);
  const [allowed, setAllowed] = useState<ReadonlySet<string>>(VIEW.allowed);
  const change = (word: string, isAllowed: boolean) => setAllowed(now => new Set(isAllowed ? [...now, word] : [...now].filter(w => w !== word)));
  const end = () => setIsAsking(false);

  return (
    <Screen role="none" $bright={behind === "bright"} $dark={behind === "dark"}>
      <Fakes fakes={[...approvedIconFakes(), fake(useQuestionIcon, () => ({ icon: approvedIconFile("Photos") }))]}>
        {isAsking
          ? <QuestionCard view={{ ...VIEW, allowed }} words={WORDS[words]} onChange={change} onAnswer={end} onRefuse={end} onClose={end} onMove={() => {}} />
          : <Button onPress={() => setIsAsking(true)}>Ask Again</Button>}
      </Fakes>
    </Screen>
  );
};

//
// Entries.
//

export const FirstDialog = entry("App’s first dialog", () => {
  const k = useKnobs({ words: knob<Words>("today", ["today", "one", "two", "three"]), behind: knob<Behind>("bright", ["bright", "dark"]) });
  return (
    <Preview>
      <Page>
        <Desk words={k.words} behind={k.behind} />
        <Controls role="none">
          <SegmentedControl label="Words" size="small" options={WORD_CHOICES} value={k.words} onChange={v => setKnobs({ words: v })} />
          <SegmentedControl label="Behind" size="small" options={BEHIND_CHOICES} value={k.behind} onChange={v => setKnobs({ behind: v })} />
        </Controls>
      </Page>
    </Preview>
  );
}, { group: "Desktop/Questions", size: "content" });
