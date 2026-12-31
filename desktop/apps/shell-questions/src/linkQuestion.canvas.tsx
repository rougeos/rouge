// The question whether an app may be linked to a development environment (T2357) over a plain
// desktop: with one environment, with several, and once linked with the app open. The dialogs are the
// ones that ship; the app and the environments are made up.
import { useState, type FC } from "react";
import { entry } from "@rouge-kit/canvas";
import { Button, Column, Preview, Row } from "@rouge-kit/components";
import { approvedIconFakes, approvedIconFile } from "@rouge-kit/components/canvas-icons";
import { Fakes } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { LinkCard } from "./linkCard.tsx";
import type { LinkQuestion } from "./useLinkQuestion.ts";

//
// Constants.
//

const ENVIRONMENTS = [{ id: "1", name: "work" }, { id: "2", name: "home-server" }, { id: "3", name: "experiments" }];
const ASKING: LinkQuestion = {
  number: "1",
  appName: "Editor",
  icon: approvedIconFile("Notes"),
  stage: "asking",
  environments: ENVIRONMENTS.slice(0, 1),
  chosen: ENVIRONMENTS[0]!,
  isOpen: true,
  failure: undefined,
  reached: 0,
};

const RUNNING: LinkQuestion = { ...ASKING, appName: "Zed", stage: "linked" };
const CLOSED: LinkQuestion = { ...RUNNING, isOpen: false };

//
// Props.
//

interface DeskProps {
  readonly first: LinkQuestion;
  readonly closedDesign: "today" | "proposed" | "alternative";
}

interface ChoiceProps extends DeskProps {
  readonly caption: string;
}

//
// Style.
//

const Desks = tiwi(Row)`
  gap-3
`;

const Choices = tiwi(Column)`
  gap-4
`;

const Captioned = tiwi(Column)`
  gap-1
`;

const Caption = tiwi.text`
  text-xs
  font-semibold
  text-primary
`;

const Screen = tiwi(Column)`
  w-[432px]
  h-[480px]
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

const Desk: FC<DeskProps> = props => {
  const { first, closedDesign } = props;
  const [question, setQuestion] = useState<LinkQuestion | undefined>(first);
  const close = () => setQuestion(undefined);
  const choose = (id: string) => setQuestion(now => now && { ...now, chosen: now.environments.find(one => one.id === id)! });

  return (
    <Screen role="none">
      <Fakes fakes={approvedIconFakes()}>
        {question ? (
          <LinkCard question={question} closedDesign={closedDesign} onOpen={() => {}} onChoose={choose} onLink={() => setQuestion({ ...question, stage: "linked" })} onRefuse={close} onClose={close} onStartAgain={close} onMove={() => {}} />
        ) : <Button onPress={() => setQuestion(first)}>Ask Again</Button>}
      </Fakes>
    </Screen>
  );
};

const Choice: FC<ChoiceProps> = props => {
  const { caption, first, closedDesign } = props;

  return (
    <Captioned role="none">
      <Caption>{caption}</Caption>
      <Desk first={first} closedDesign={closedDesign} />
    </Captioned>
  );
};

//
// Entries.
//

export const LinkToAnEnvironment = entry("Link to an environment", () => (
  <Preview>
    <Desks role="none">
      <Desk first={ASKING} closedDesign="today" />
      <Desk first={{ ...ASKING, environments: ENVIRONMENTS }} closedDesign="today" />
      <Desk first={{ ...ASKING, stage: "linked" }} closedDesign="today" />
    </Desks>
  </Preview>
), { group: "Desktop/Questions", size: "content" });

// After Link (T2971): the app still runs, or has no window any more.
export const AfterLinking = entry("After Link: the app is closed", () => (
  <Preview>
    <Choices role="none">
      <Desks role="none">
        <Choice caption="1. Still running (today)" first={RUNNING} closedDesign="today" />
        <Choice caption="2. Closed (today)" first={CLOSED} closedDesign="today" />
      </Desks>
      <Desks role="none">
        <Choice caption="3. Closed (the task’s proposal)" first={CLOSED} closedDesign="proposed" />
        <Choice caption="4. Closed (other words)" first={CLOSED} closedDesign="alternative" />
      </Desks>
    </Choices>
  </Preview>
), { group: "Desktop/Questions", size: "content" });
