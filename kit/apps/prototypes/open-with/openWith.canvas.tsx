// The chooser's design round (T625): the window that asks which app opens a file. It starts from what
// T644 has drawn for Files (its words, its rules) and adds the apps' icons, long lists, the other apps
// after the suggested ones, no app at all, and what is said when the file opened and the choice was not
// saved. Everything is made up: nothing is opened, saved or installed.
import { useState, type FC, type ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { Button, Column, Preview, Row, SegmentedControl } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { Files } from "../files/files.tsx";
import { FIXTURE, NOW } from "../files/fixture.ts";
import { LEASE_ROW, LONG_NAMES, MANY, NO_APP, NO_DEFAULT, OTHER, type Asked } from "./fixture.ts";
import { OpenWithAnswers, type Answers } from "./openWithAnswers.tsx";
import { OpenWithChooser } from "./openWithChooser.tsx";
import { OpenWithRadios } from "./openWithRadios.tsx";

//
// Types.
//

type Outcome = Exclude<Answers, "othersChanged"> | "both";

//
// Constants.
//

const GROUP = "Prototypes/Open With";

const OUTCOMES: { value: Outcome; label: string }[] = [
  { value: "both", label: "Both go well" },
  { value: "notSaved", label: "Not saved" },
  { value: "notKnown", label: "Not known" },
  { value: "notOpened", label: "Not opened" },
];

const nothing = () => {};

//
// Props.
//

interface PlayProps {
  readonly asked: Asked;
  readonly testID: string;
}

interface CaseProps {
  readonly caption: string;
  readonly height: "answers" | "chooser" | "low";
  readonly children: ReactNode;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-4
`;

const Cases = tiwi(Row)`
  items-start
  gap-6
`;

const Knobs = tiwi(Row)`
  items-center
  gap-3
`;

const Caption = tiwi.text`
  text-xs
  text-secondary
  whitespace-normal
`;

const Labelled = tiwi(Column)`
  gap-1.5

  ${{
    height: {
      answers: "w-[432px]",
      chooser: "w-[432px]",
      low: "w-[680px]",
    },
  }}
`;

const Behind = tiwi.view`
  relative
  w-[980px]
  h-[600px]
`;

// A window clips what it draws over itself to its own corners.
const Over = tiwi.view`
  absolute
  inset-0
  overflow-hidden
  rounded-[18px]
  corner-continuous
`;

const Stage = tiwi.view`
  relative
  rounded-xl
  corner-continuous
  overflow-hidden
  bg-window-content

  ${{
    height: {
      answers: `
        w-[432px]
        h-[280px]
      `,
      chooser: `
        w-[432px]
        h-[540px]
      `,
      low: `
        w-[680px]
        h-[360px]
      `,
    },
  }}
`;

//
// Component.
//

const Case: FC<CaseProps> = props => {
  const { caption, height, children } = props;
  return (
    <Labelled $height={height}>
      <Caption>{caption}</Caption>
      <Preview><Stage $height={height}>{children}</Stage></Preview>
    </Labelled>
  );
};

const Play: FC<PlayProps> = props => {
  const { asked, testID } = props;
  const [outcome, setOutcome] = useState<Outcome>("both");
  const [shown, setShown] = useState<"chooser" | "answers" | "nothing">("chooser");
  const [did, setDid] = useState("");
  const apps = [...asked.suggested, ...asked.others];
  const [appName, setAppName] = useState("");

  const open = (id: string, isAlways: boolean) => {
    const name = apps.find(a => a.id === id)?.name ?? "";
    setAppName(name);
    setDid(isAlways ? `Opened in ${name}, and set as the default` : `Opened once in ${name}`);
    setShown(isAlways && outcome !== "both" ? "answers" : "nothing");
  };

  return (
    <Page>
      <Knobs>
        <SegmentedControl label="With Always on" options={OUTCOMES} value={outcome} testID={`${testID}-outcome`} onChange={setOutcome} />
        <Button testID={`${testID}-again`} onPress={() => setShown("chooser")}>Ask Again</Button>
        <Caption>{shown === "nothing" ? did : "What happens when Open is pressed with Always on"}</Caption>
      </Knobs>
      <Behind>
        <Files initialSelection={[LEASE_ROW]} testID={`${testID}-files`} />
        {shown === "nothing" ? undefined : (
          <Preview><Over>
            {shown === "chooser" ? (
              <OpenWithChooser
                asked={asked}
                testID={testID}
                onOpen={open}
                onFindInStore={() => setShown("nothing")}
                onCancel={() => {
                  setDid("Canceled: nothing was opened");
                  setShown("nothing");
                }}
              />
            ) : (
              <OpenWithAnswers
                answers={outcome === "both" ? "notSaved" : outcome}
                fileName={asked.fileName}
                fileType={asked.fileType}
                appName={appName}
                hadDefault={!!asked.defaultId}
                testID={`${testID}-answers`}
                onRepair={() => setShown(outcome === "notOpened" ? "chooser" : "nothing")}
                onClose={() => setShown("nothing")}
              />
            )}
          </Over></Preview>
        )}
      </Behind>
    </Page>
  );
};

//
// Entries.
//

export const NoAppSet = entry("Open With: no app is set", () => (
  <Play asked={NO_DEFAULT} testID="choose" />
), { group: GROUP, size: [1028, 700], padding: 24, background: "sunken", db: FIXTURE, now: NOW });

export const FromMenu = entry("Open With: from Open With > Other", () => (
  <Play asked={OTHER} testID="other" />
), { group: GROUP, size: [1028, 700], padding: 24, background: "sunken", db: FIXTURE, now: NOW });

export const Forms = entry("Open With: a list or radio buttons (compare)", () => (
  <Page>
    <Cases>
      <Case caption="A, my pick: a list with the apps' icons, the suggested ones first. A suggested app is chosen and Always is on." height="chooser">
        <OpenWithChooser asked={NO_DEFAULT} initialChoice="preview" isInitiallyAlways testID="form-list" onOpen={nothing} onFindInStore={nothing} onCancel={nothing} />
      </Case>
      <Case caption="B: radio buttons, only the apps that say they open the file (as drawn for Files in T644)." height="chooser">
        <OpenWithRadios asked={NO_DEFAULT} initialChoice="preview" testID="form-radio" onDone={nothing} />
      </Case>
    </Cases>
  </Page>
), { group: GROUP, size: [936, 640], padding: 24, background: "sunken" });

export const Sizes = entry("Open With: long names, many apps, another app", () => (
  <Cases>
    <Case caption="A long file name and a long app name; the default is marked." height="chooser">
      <OpenWithChooser asked={LONG_NAMES} initialChoice="budget" testID="long" onOpen={nothing} onFindInStore={nothing} onCancel={nothing} />
    </Case>
    <Case caption="Fourteen suggested apps of a hundred and fifty: the list keeps its height and scrolls." height="chooser">
      <OpenWithChooser asked={MANY} testID="many" onOpen={nothing} onFindInStore={nothing} onCancel={nothing} />
    </Case>
    <Case caption="An app that does not say it opens the file: once only, so Always is not offered." height="chooser">
      <OpenWithChooser asked={NO_DEFAULT} initialChoice="browser" testID="another" onOpen={nothing} onFindInStore={nothing} onCancel={nothing} />
    </Case>
  </Cases>
), { group: GROUP, size: [1392, 640], padding: 24, background: "sunken" });

export const NoApp = entry("Open With: no app opens it", () => (
  <Cases>
    <Case caption="No app says it opens the file: any other can be tried, or one found in the Store (its words are a proposal)." height="chooser">
      <OpenWithChooser asked={NO_APP} testID="none" onOpen={nothing} onFindInStore={nothing} onCancel={nothing} />
    </Case>
    <Case caption="The same if other apps may not be tried." height="answers">
      <OpenWithChooser asked={{ ...NO_APP, others: [] }} testID="none-strict" onOpen={nothing} onFindInStore={nothing} onCancel={nothing} />
    </Case>
  </Cases>
), { group: GROUP, size: [936, 640], padding: 24, background: "sunken" });

export const AnswersApart = entry("Open With: the file and the choice each have an answer", () => (
  <Page>
    <Cases>
      <Case caption="It opened; the choice was not saved." height="answers">
        <OpenWithAnswers answers="notSaved" fileName="Lease.pdf" fileType="PDF document" appName="Preview" hadDefault={false} testID="not-saved" onRepair={nothing} onClose={nothing} />
      </Case>
      <Case caption="It opened; no answer about the choice." height="answers">
        <OpenWithAnswers answers="notKnown" fileName="Lease.pdf" fileType="PDF document" appName="Preview" hadDefault={false} testID="not-known" onRepair={nothing} onClose={nothing} />
      </Case>
    </Cases>
    <Cases>
      <Case caption="The choice was saved; the app did not start." height="answers">
        <OpenWithAnswers answers="notOpened" fileName="Lease.pdf" fileType="PDF document" appName="Preview" hadDefault={false} testID="not-opened" onRepair={nothing} onClose={nothing} />
      </Case>
      <Case caption="Both went well, but another program changed other choices meanwhile." height="answers">
        <OpenWithAnswers answers="othersChanged" fileName="Lease.pdf" fileType="PDF document" appName="Preview" hadDefault testID="others-changed" onRepair={nothing} onClose={nothing} />
      </Case>
    </Cases>
  </Page>
), { group: GROUP, size: [936, 700], padding: 24, background: "sunken" });

export const Tight = entry("Open With: a low window, unreadable settings", () => (
  <Cases>
    <Case caption="Files' smallest window, 680 by 360." height="low">
      <OpenWithChooser asked={NO_DEFAULT} testID="low" onOpen={nothing} onFindInStore={nothing} onCancel={nothing} />
    </Case>
    <Case caption="The person's choices cannot be read: every app opens once." height="chooser">
      <OpenWithChooser asked={NO_DEFAULT} initialChoice="preview" isUnreadable testID="unreadable" onOpen={nothing} onFindInStore={nothing} onCancel={nothing} />
    </Case>
  </Cases>
), { group: GROUP, size: [1184, 640], padding: 24, background: "sunken" });
