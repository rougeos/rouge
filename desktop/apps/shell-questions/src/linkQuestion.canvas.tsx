// The question whether an app may be linked to a development environment (T2357) over a plain
// desktop: with one environment, with several, and once linked with the app open. And the same card for
// an app that was opened and needs an environment to work (D585). The dialogs are the ones that ship;
// the app and the environments are made up.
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
const NEEDED: LinkQuestion = { ...ASKING, appName: "Code Studio", stage: "needed", isOpen: false };
const NONE: LinkQuestion = { ...NEEDED, stage: "noEnvironment", environments: [], chosen: undefined, isSettingsOffered: true };

//
// Props.
//

interface DeskProps {
  readonly first: LinkQuestion;
}

//
// Style.
//

const Desks = tiwi(Row)`
  gap-3
`;

const Rows = tiwi(Column)`
  gap-3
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
  const { first } = props;
  const [question, setQuestion] = useState<LinkQuestion | undefined>(first);
  const close = () => setQuestion(undefined);
  const choose = (id: string) => setQuestion(now => now && { ...now, chosen: now.environments.find(one => one.id === id)! });

  return (
    <Screen role="none">
      <Fakes fakes={approvedIconFakes()}>
        {question ? (
          <LinkCard question={question} onChoose={choose} onLink={() => setQuestion({ ...question, stage: "linked" })} onRefuse={close} onClose={close} onStartAgain={close} onOpenSettings={close} onMove={() => {}} />
        ) : <Button onPress={() => setQuestion(first)}>Ask Again</Button>}
      </Fakes>
    </Screen>
  );
};

//
// Entries.
//

export const LinkToAnEnvironment = entry("Link to an environment", () => (
  <Preview>
    <Desks role="none">
      <Desk first={ASKING} />
      <Desk first={{ ...ASKING, environments: ENVIRONMENTS }} />
      <Desk first={{ ...ASKING, stage: "linked" }} />
    </Desks>
  </Preview>
), { group: "Desktop/Questions", size: "content" });

export const AppThatNeedsAnEnvironment = entry("An app that needs an environment", () => (
  <Preview>
    <Desks role="none">
      <Desk first={NEEDED} />
      <Desk first={NONE} />
      <Desk first={{ ...NONE, stage: "noDevMode", isSettingsOffered: false }} />
      <Desk first={{ ...NONE, stage: "noDevMode", isAdministrator: true }} />
    </Desks>
  </Preview>
), { group: "Desktop/Questions", size: "content" });

export const AppThatNeedsAnEnvironmentMore = entry("An app that needs an environment, more states", () => (
  <Preview>
    <Rows role="none">
      <Desks role="none">
        <Desk first={{ ...NEEDED, environments: ENVIRONMENTS }} />
        <Desk first={{ ...NEEDED, download: { state: "waiting", isMetered: false } }} />
        <Desk first={{ ...NEEDED, download: { state: "waiting", isMetered: true } }} />
      </Desks>
      <Desks role="none">
        <Desk first={{ ...NEEDED, download: { state: "fetching", isMetered: false } }} />
        <Desk first={{ ...NEEDED, download: { state: "failed", reason: "diskFull", isMetered: false } }} />
        <Desk first={{ ...NEEDED, failure: "notLinked" }} />
      </Desks>
    </Rows>
  </Preview>
), { group: "Desktop/Questions", size: "content" });
