// The card of an app's first start, and of a new build that asks for more: who asks, what there is to
// warn of, the switches and the two buttons. It is the library's Dialog with what Dialog lacks: an
// icon, no default button, and not taking the keyboard by itself.
import { useEffect, useRef, type FC } from "react";
import { AppIcon, Button, Column, CutTextTooltip, Row } from "@rouge-kit/components";
import { Tr, t } from "@rouge-kit/intl";
import { native, type HostNode } from "@rouge-kit/react";
import { isEveryFolder } from "@rouge-kit/system";
import { tiwi } from "@rouge-kit/style";
import { AskedList } from "./askedList.tsx";
import { asker, plain } from "@rouge-kit/open-with/plain-text";
import { folderWord, isAnyFolderAllowed } from "./folderChoice.ts";
import type { QuestionView } from "./questionFlow.ts";
import { riskLines } from "./riskLines.ts";
import { RiskWarning } from "./riskWarning.tsx";
import { useQuestionIcon } from "./useQuestionIcon.ts";

//
// Constants.
//

const PUBLISHER_MAX = 88;

//
// Props.
//

interface QuestionCardProps {
  readonly view: QuestionView;
  readonly onChange: (word: string, isAllowed: boolean) => void;
  readonly onAnswer: () => void;
  readonly onRefuse: () => void;
  readonly onClose: () => void;
  /** A press on a part of the card that is no control: it can be dragged by it. */
  readonly onMove: () => void;
  /** A picture drawn here is behind it, as on the canvas: the blur is then the renderer's. */
  readonly isOverPicture?: boolean;
}

//
// Style.
//

const Panel = tiwi(Column)`
  w-[440px]
  max-w-full
  max-h-full
  min-h-0
  shrink
  my-4
  py-6
  gap-4
  rounded-[20px]
  corner-continuous
  bg-chrome
  translucent:bg-material
  text-primary
  border-hairline
  border-line-2
  shadow-dialog

  ${{
    pictured: `
      bg-material
      backdrop-material
    `,
  }}
`;

const Inside = tiwi(Column)`
  gap-4
  shrink
  min-h-0
`;

const Title = tiwi.text`
  shrink-0
  mx-6
  text-xl
  font-semibold
  truncate-fade
`;

const Identity = tiwi(Row)`
  items-center
  gap-3
  shrink-0
  mx-6
  my-2
`;

const Names = tiwi(Column)`
  flex-1
  min-w-0
`;

const Name = tiwi.text`
  text-xs
  font-semibold
  truncate-fade
`;

// One line each: the texts in them are strangers'. The publisher's wraps, so that the word after it,
// which is ours, is seen.
const Fact = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  truncate-fade
`;

const Published = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  whitespace-normal
`;

const Warned = tiwi(Column)`
  shrink-0
  mx-6
`;

const Note = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  whitespace-normal
`;

const Nothing = tiwi.text`
  shrink-0
  mx-6
  text-xs
  text-secondary
  whitespace-normal
`;

// Six rows stand whole; from the seventh on they scroll, and half a row at the edge says so. They scroll
// sooner when the screen is too low. What is above and below them stays in sight.
const Middle = tiwi.scroll`
  flex
  flex-col
  shrink
  min-h-0
  max-h-[296px]
  px-6
  gap-2
  scroll-fade
  scroll-fade-min-0
`;

// What failed stands left of the buttons, or on a line of its own above them when it does not fit.
const Actions = tiwi(Row)`
  flex-wrap
  items-center
  justify-end
  shrink-0
  gap-2
  mx-6

  ${{
    failed: "justify-start",
  }}
`;

const Failed = tiwi.text`
  min-w-0
  max-w-full
  text-xs
  text-danger
  whitespace-normal
`;

const Pair = tiwi(Row)`
  justify-end
  grow
  gap-2
`;

// The answer's own box, for the focus to be sent to.
const Last = tiwi.view`
  flex
`;

// Tab stays inside, as in the library's modal dialog: a stop before the first control and one after
// the last, each sending the focus to the other end.
const Stop = tiwi.view`
  absolute
  size-px
`;

//
// Component.
//

export const QuestionCard: FC<QuestionCardProps> = props => {
  const { view, onChange, onAnswer, onRefuse, onClose, onMove, isOverPicture = false } = props;
  const { question, isAsked, reached, isDefault, allowed, isFailed } = view;
  const { id, name: givenName, nameFrom, source: givenSource, publisher: givenPublisher, isPackagedBySource, risks, kind, isRunning, permissions } = question;
  const { icon } = useQuestionIcon(id);
  const inside = useRef<HostNode>(null);
  const last = useRef<HostNode>(null);
  const isTakingFocus = isAsked || reached > 0;
  useEffect(() => {
    if (isTakingFocus && inside.current) {
      void native.focusFirst(inside.current);
    }
  }, [isAsked, reached]);
  const isUpdate = kind === "update";
  const [{ name, isId }, source] = [asker(givenName, id), plain(givenSource)];
  // A package that the source made: one line names it, and no maker is called confirmed.
  const isPackaged = isPackagedBySource === true;
  const publisher = givenPublisher === undefined || isPackagedBySource === true ? undefined : plain(givenPublisher);
  // (What is drawn of a long publisher keeps its start and its end; a screen reader has it whole.)
  const drawnPublisher = publisher === undefined || givenPublisher!.length <= PUBLISHER_MAX
    ? publisher
    : plain(`${givenPublisher!.slice(0, PUBLISHER_MAX / 2)}…${givenPublisher!.slice(-PUBLISHER_MAX / 2)}`);
  // Where only some folders are asked for, the note says no more than the row does.
  const files = permissions.find(p => p.word === "files");
  const folders = files?.folders;
  const hasFiles = isAnyFolderAllowed(files, allowed);
  const hasNote = isRunning && hasFiles;
  const isAllFolders = folders === "not-known" || isEveryFolder(folders);
  const appId = plain(id);
  // (Where the id stands for the name it is not told a second time.)
  const isIdShown = !isId && nameFrom === "app" && givenName !== id;
  const failure = t`Not saved. Try again.`;
  // For who hears the card: its name, the title and then a sentence each. A screen reader says it once, and
  // then those of the card's texts of three words or more that the name does not hold: the drawn ones are in it
  // word for word, so that only the note is said from the card itself. (A dialog's description it says twice
  // where the dialog is what it comes to: Orca 50.3 and 51.2.) Without the sentences it would leave out the
  // short texts, the app's name too. The name is the app's own text: it is last, after words that say so, and
  // nothing of ours comes after it. What fails is announced by itself, and the note has no role: neither changes
  // the card's name.
  const heard = [
    ...riskLines(risks, false).map(({ text }) => String(text)),
    ...(givenSource !== "" ? [isPackaged ? t.string`Packaged by ${source}.` : t.string`From ${source}.`] : []),
    ...(publisher !== undefined ? [t.string`Published by ${publisher}, confirmed.`] : []),
    ...(permissions.length ? [] : [t.string`Asks for no permissions.`]),
    ...(isIdShown ? [t.string`Its ID is ${appId}.`] : []),
    isId ? t.string`Its ID is ${appId}.` : t.string`The app calls itself ${name}.`,
  ];
  const title = isUpdate ? t`This App Asks for More` : t`Open New App`;
  // The note that a switch brings is announced as the switch is turned on.
  const change = (word: string, isAllowed: boolean) => {
    if (isRunning && (word === "files" || word.startsWith(folderWord(""))) && isAllowed && inside.current) {
      native.say(inside.current, isAllFolders
        ? t.string`This app can use your files the next time you open it.`
        : t.string`This app can use those files the next time you open it.`);
    }
    onChange(word, isAllowed);
  };

  return (
    <Panel isWindowMaterial $pictured={isOverPicture} role="dialog" aria-label={[String(title), ...heard].join("\n")} testID="question-card" takesPointer keys={["Escape"]} onKeyDown={onClose}
      // The library gives a press to the innermost that listens: a control keeps its own.
      onTrack={e => e.phase === "down" ? onMove() : undefined}>
      {isTakingFocus ? <Stop role="none" focusable onFocus={() => void (last.current && native.focusFirst(last.current))} /> : undefined}
      <Inside ref={inside} role="none">
        <Title role="heading">{title}</Title>
        <Identity role="none">
          <AppIcon icon={icon} size={48} />
          <Names role="group">
            <Name>{name}</Name>
            {givenSource !== "" ? <Fact>{isPackaged ? <Tr>Packaged by {source}</Tr> : <Tr>From {source}</Tr>}</Fact> : undefined}
            {drawnPublisher !== undefined ? <Published><Tr>Published by {drawnPublisher}, confirmed</Tr></Published> : undefined}
            {isIdShown ? <Fact>{appId}</Fact> : undefined}
          </Names>
        </Identity>
        {risks.length ? <Warned role="none"><RiskWarning risks={risks} isAlone={false} isInset={false} /></Warned> : undefined}
        {permissions.length ? (
          <Middle testID="question-middle">
            <CutTextTooltip isEnabled testID="question-cut">
              <AskedList permissions={permissions} allowed={allowed} onChange={change} />
            </CutTextTooltip>
            {hasNote ? (
              <Note>
                {isAllFolders
                  ? <Tr>{name} can use your files the next time you open it.</Tr>
                  : <Tr>{name} can use those files the next time you open it.</Tr>}
              </Note>
            ) : undefined}
          </Middle>
        ) : <Nothing><Tr>Asks for no permissions</Tr></Nothing>}
        <Actions role="none" $failed={isFailed}>
          {isFailed ? <Failed role="alert" testID="question-failed">{failure}</Failed> : undefined}
          <Pair role="none">
            <Button size="large" testID="question-close" onPress={onRefuse}>{isUpdate ? t`Not Now` : t`Don’t Open`}</Button>
            {/* With something to warn of neither button is the default, and neither is louder. */}
            <Last ref={last} role="none">
              <Button size="large" variant={isDefault ? "primary" : "base"} isDefault={isDefault} testID="question-answer" onPress={onAnswer}>
                {isUpdate ? t`Done` : t`Open`}
              </Button>
            </Last>
          </Pair>
        </Actions>
      </Inside>
      {isTakingFocus ? <Stop role="none" focusable onFocus={() => void (inside.current && native.focusFirst(inside.current))} /> : undefined}
    </Panel>
  );
};
