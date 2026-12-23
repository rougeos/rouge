// The chooser's design round (T625, in T644's thread): the window that asks which app opens a file. It
// starts from what T644 has drawn for Files (its words, its rules, its six examples) and adds the apps'
// icons, long lists, the other apps after the suggested ones, no app at all, and what is said when the
// file opened and the choice was not saved. Everything is made up: nothing is opened, saved or installed.
import type { FC, ReactNode } from "react";
import { entry } from "@rouge-kit/canvas";
import { Column, Preview, Row } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { FIXTURE, NOW } from "../files/fixture.ts";
import { DEFAULT_GONE, LONG_NAMES, MANY, NO_APP, NO_DEFAULT, ONLY_ONE, OTHER, UNREADABLE, type Asked } from "./fixture.ts";
import { OpenWithAnswers, type Answers } from "./openWithAnswers.tsx";
import { OpenWithChooser } from "./openWithChooser.tsx";
import { OpenWithPlay } from "./openWithPlay.tsx";
import { OpenWithRadios } from "./openWithRadios.tsx";

//
// Constants.
//

const GROUP = "Prototypes/Open With";

const HEIGHTS = { answers: 264, chooser: 560, low: 360 };

const nothing = () => {};

//
// Props.
//

type StageHeight = keyof typeof HEIGHTS;

interface CaseProps {
  readonly caption: string;
  readonly height: StageHeight;
  readonly children: ReactNode;
}

interface ChooserCaseProps {
  readonly caption: string;
  readonly height?: StageHeight;
  readonly asked: Asked;
  readonly initialChoice?: string;
  readonly isInitiallyAlways?: boolean;
  readonly testID: string;
}

interface AnswersCaseProps {
  readonly caption: string;
  readonly answers: Answers;
  readonly isOnce?: boolean;
  readonly hadDefault?: boolean;
  readonly testID: string;
}

//
// Style.
//

const Page = tiwi(Column)`
  gap-6
`;

const Cases = tiwi(Row)`
  items-start
  gap-6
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

// Two lines, so that the stages of a row start level.
const Caption = tiwi.text`
  h-8
  text-xs
  text-secondary
  whitespace-normal
`;

const Stage = tiwi.view`
  relative
  w-full
  rounded-xl
  corner-continuous
  overflow-hidden
  bg-window-content
`;

//
// Component.
//

const Case: FC<CaseProps> = props => {
  const { caption, height, children } = props;
  return (
    <Labelled $height={height}>
      <Caption>{caption}</Caption>
      <Preview><Stage style={{ h: HEIGHTS[height] }}>{children}</Stage></Preview>
    </Labelled>
  );
};

const ChooserCase: FC<ChooserCaseProps> = props => {
  const { caption, height = "chooser", asked, initialChoice, isInitiallyAlways, testID } = props;
  return (
    <Case caption={caption} height={height}>
      <OpenWithChooser
        asked={asked}
        windowHeight={HEIGHTS[height]}
        initialChoice={initialChoice}
        isInitiallyAlways={isInitiallyAlways}
        testID={testID}
        onOpen={nothing}
        onFindInStore={nothing}
        onCancel={nothing}
      />
    </Case>
  );
};

const AnswersCase: FC<AnswersCaseProps> = props => {
  const { caption, answers, isOnce, hadDefault = false, testID } = props;
  return (
    <Case caption={caption} height="answers">
      <OpenWithAnswers
        answers={answers}
        fileName="Lease.pdf"
        fileType="PDF document"
        appName="Preview"
        isOnce={isOnce}
        hadDefault={hadDefault}
        testID={testID}
        onRepair={nothing}
        onClose={nothing}
      />
    </Case>
  );
};

//
// Entries.
//

export const InFiles = entry("Open With: to try", () => <OpenWithPlay />, { group: GROUP, size: [1028, 700], padding: 24, background: "sunken", db: FIXTURE, now: NOW });

export const Forms = entry("Open With: a list or radio buttons (compare)", () => (
  <Cases>
    <ChooserCase caption="A, my pick: a list with the apps’ icons, the suggested ones first." asked={NO_DEFAULT} initialChoice="preview" testID="form-list" />
    <Case caption="B: radio buttons, only the apps that say they open the file (T644’s drawing)." height="chooser">
      <OpenWithRadios asked={NO_DEFAULT} initialChoice="preview" testID="form-radio" onDone={nothing} />
    </Case>
  </Cases>
), { group: GROUP, size: [936, 660], padding: 24, background: "sunken" });

export const Situations = entry("Open With: when it comes up", () => (
  <Cases>
    <ChooserCase caption="No app is set: nothing is chosen, and Open waits." asked={NO_DEFAULT} testID="no-default" />
    <ChooserCase caption="From Open With > Other: the default is marked, and chosen at first." asked={OTHER} testID="other" />
    <ChooserCase caption="The default app is not installed any more." asked={DEFAULT_GONE} testID="gone" />
  </Cases>
), { group: GROUP, size: [1392, 660], padding: 24, background: "sunken" });

export const Saving = entry("Open With: what Always can save", () => (
  <Cases>
    <ChooserCase caption="Only one app says it opens the file. It can be made the person’s choice." asked={ONLY_ONE} isInitiallyAlways testID="only" />
    <ChooserCase caption="The person’s choices cannot be read: every app opens once." asked={UNREADABLE} initialChoice="preview" testID="unreadable" />
    <ChooserCase caption="To be decided: an app that does not say it opens the file. Once only, so Always is not offered." asked={NO_DEFAULT} initialChoice="browser" testID="another" />
  </Cases>
), { group: GROUP, size: [1392, 660], padding: 24, background: "sunken" });

export const Sizes = entry("Open With: long names, many apps", () => (
  <Cases>
    <ChooserCase caption="A long file name and a long app name; the system’s default is marked." asked={LONG_NAMES} initialChoice="budget" testID="long" />
    <ChooserCase caption="Fourteen suggested apps of a hundred and fifty: the list keeps its height and scrolls." asked={MANY} testID="many" />
  </Cases>
), { group: GROUP, size: [936, 660], padding: 24, background: "sunken" });

export const Low = entry("Open With: Files’ smallest window", () => (
  <Page>
    <Cases>
      <ChooserCase caption="680 by 360: the list gives way, and Always and the buttons stay." height="low" asked={NO_DEFAULT} initialChoice="preview" testID="low" />
      <ChooserCase caption="The default app is gone: one line more above the list." height="low" asked={DEFAULT_GONE} testID="low-gone" />
    </Cases>
    <ChooserCase caption="No app says it opens the file." height="low" asked={NO_APP} testID="low-none" />
  </Page>
), { group: GROUP, size: [1432, 880], padding: 24, background: "sunken" });

export const NoApp = entry("Open With: no app opens it", () => (
  <Cases>
    <ChooserCase caption="No app says it opens the file. If others may be tried (to be decided), they are listed. The Store’s words are a proposal." asked={NO_APP} testID="none" />
    <ChooserCase caption="The same if others may not be tried." height="answers" asked={{ ...NO_APP, others: [] }} testID="none-strict" />
    <ChooserCase caption="And when the person’s own app is gone, with no other." height="answers" asked={{ ...NO_APP, others: [], isDefaultGone: true }} testID="none-gone" />
  </Cases>
), { group: GROUP, size: [1392, 660], padding: 24, background: "sunken" });

export const AnswersApart = entry("Open With: the file and the choice each have an answer", () => (
  <Page>
    <Cases>
      <AnswersCase caption="It opened; the choice was not saved." answers="notSaved" testID="not-saved" />
      <AnswersCase caption="It opened; no answer about the choice." answers="notKnown" testID="not-known" />
      <AnswersCase caption="Both went well, but another program changed other choices meanwhile." answers="othersChanged" hadDefault testID="others-changed" />
    </Cases>
    <Cases>
      <AnswersCase caption="The choice was saved; the app did not start." answers="notOpened" testID="not-opened" />
      <AnswersCase caption="Opened once: the app did not start." answers="notOpened" isOnce testID="not-opened-once" />
    </Cases>
  </Page>
), { group: GROUP, size: [1392, 690], padding: 24, background: "sunken" });
