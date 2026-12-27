// An app's first start, as the person meets it (T1734): a desktop with one window, and the dialog of
// the system in the middle of the screen. The apps are made up and nothing is started or saved.
import { useState, type FC } from "react";
import { entry, knob, setKnobs, useKnobs } from "@rouge-kit/canvas";
import { Button, SegmentedControl } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { Desktop } from "../desktop/desktop.tsx";
import { FIXTURE as FILES, NOW } from "../files/fixture.ts";
import { FIXTURE as MESSAGES } from "../messages/fixture.ts";
import { AloneNotice } from "./aloneNotice.tsx";
import { AppTile } from "./appTile.tsx";
import { CASES, type CaseId } from "./cases.ts";
import { PermissionDialog, type Look } from "./permissionDialog.tsx";
import { english, german } from "./strings.ts";

//
// Types.
//

/** How the question on screen came: there as the entry opens, by itself, or by the person's press. */
type Came = "shown" | "itself" | "press";

//
// Constants.
//

const CASE_CHOICES: { value: CaseId; label: string }[] = [
  { value: "confirmed", label: "Confirmed" },
  { value: "unnamed", label: "No publisher name" },
  { value: "unconfirmed", label: "Not confirmed" },
  { value: "nothing", label: "Asks nothing" },
  { value: "update", label: "Update" },
  { value: "long", label: "Long" },
  { value: "german", label: "German" },
  { value: "failing", label: "Saving fails" },
  { value: "later", label: "Asked later" },
];

const LOOKS: { value: Look; label: string }[] = [
  { value: "app", label: "A: app first" },
  { value: "buttons", label: "B: warning by the buttons" },
];

const GOOD_FOR: Record<Look, string> = {
  app: "A: you see who asks, and the warning about them, before you read what they ask for.",
  buttons: "B: shorter, and the warning is read as the hand reaches the buttons. The icon is at the title’s end.",
};

//
// Props.
//

interface FirstStartProps {
  readonly id: CaseId;
  readonly look: Look;
}

//
// Style.
//

const Page = tiwi.view`
  flex
  flex-col
  gap-3
`;

const ScreenBox = tiwi.view`
  relative
  w-[1280px]
  h-[800px]
  overflow-hidden
`;

const Middle = tiwi.view`
  absolute
  top-7
  bottom-0
  start-0
  end-0
  flex
  items-center
  justify-center
  py-4
`;

const Corner = tiwi.view`
  absolute
  top-10
  end-3
`;

const Opening = tiwi.view`
  flex
  flex-row
  items-center
  gap-1.5
  px-2
`;

const OpeningWords = tiwi.text`
  text-xs
  text-primary
`;

const Controls = tiwi.view`
  flex
  flex-row
  flex-wrap
  items-center
  gap-4
`;

const Note = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
  w-[1280px]
`;

//
// Component.
//

const FirstStart: FC<FirstStartProps> = props => {
  const { id, look } = props;
  const [came, setCame] = useState<Came | undefined>("shown");
  const [times, setTimes] = useState(0);
  const [isFailed, setIsFailed] = useState(id === "failing");
  const [outcome, setOutcome] = useState<"opening" | "closed" | "answered" | undefined>(undefined);
  const asking = CASES[id];
  const text = id === "german" ? german : english;
  const ask = (how: Came) => {
    setCame(how);
    setTimes(n => n + 1);
    setIsFailed(false);
    setOutcome(undefined);
  };
  const end = (how: "opening" | "closed" | "answered") => {
    setCame(undefined);
    setOutcome(how);
  };
  const answer = () => {
    if (id === "failing") {
      setIsFailed(true);
    } else {
      end(asking.kind === "update" ? "answered" : "opening");
    }
  };

  return (
    <Page>
      <ScreenBox>
        <Desktop initialFocus="files" showsFocusedOnly testID="first" statusEnd={outcome === "opening" ? (
          <Opening role="status">
            <AppTile tile={asking.tile} size={16} />
            <OpeningWords>{`${asking.name} is opening`}</OpeningWords>
          </Opening>
        ) : undefined} />
        {came === undefined ? undefined : id === "later" ? (
          <Corner role="none">
            <AloneNotice key={times} asking={asking} text={text} testID="alone" onAnswer={() => end("answered")} />
          </Corner>
        ) : (
          <Middle role="none">
            <PermissionDialog key={times} asking={asking} look={look} text={text} hasKeyboard={came === "press"} isFailed={isFailed}
              testID="ask" onAnswer={answer} onClose={() => end("closed")} />
          </Middle>
        )}
      </ScreenBox>
      <Controls>
        <SegmentedControl label="Case" options={CASE_CHOICES} value={id} size="small" testID="first-case" onChange={v => setKnobs({ case: v })} />
      </Controls>
      <Controls>
        <SegmentedControl label="Look" options={LOOKS} value={look} size="small" testID="first-look" onChange={v => setKnobs({ look: v })} />
        <Button size="small" testID="first-press" onPress={() => ask("press")}>I Open the App</Button>
        <Button size="small" testID="first-itself" onPress={() => ask("itself")}>It Comes by Itself</Button>
      </Controls>
      <Note>{outcome === "closed" ? "Closed without an answer: nothing is kept, and it asks again the next time." : GOOD_FOR[look]}</Note>
    </Page>
  );
};

//
// Entries.
//

export const AppsFirstDialog = entry("App's first dialog", () => {
  const k = useKnobs({
    case: knob<CaseId>("confirmed", CASE_CHOICES.map(c => c.value)),
    look: knob<Look>("app", LOOKS.map(c => c.value)),
  });
  return <FirstStart key={`${k.case}-${k.look}`} id={k.case} look={k.look} />;
}, { group: "Prototypes/App permissions", size: [1328, 920], padding: 24, background: "sunken", db: `${FILES}\n${MESSAGES}`, now: NOW });
