// The card of an app's first start, and of a new build that asks for more: who asks, what there is to
// warn of, the switches and the two buttons. It is the library's Dialog with what Dialog lacks: an
// icon, no default button, and not taking the keyboard by itself.
import { useEffect, useRef, type FC } from "react";
import { AppIcon, Button, Column, Row } from "@rouge-kit/components";
import { Tr, t, type Text } from "@rouge-kit/intl";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { AskedList } from "./askedList.tsx";
import { plain } from "./plainText.ts";
import type { QuestionView } from "./questionFlow.ts";
import { riskLines } from "./riskLines.ts";
import { RiskWarning } from "./riskWarning.tsx";
import { useQuestionIcon } from "./useQuestionIcon.ts";

//
// Types.
//

/** Other words than the card's own, for the canvas to show while the owner chooses (T2540). */
export interface QuestionWords {
  readonly title: Text;
  /** Right over the switches. */
  readonly heading: Text | undefined;
  /** Between who asks and the switches. */
  readonly line: Text | undefined;
}

//
// Props.
//

interface QuestionCardProps {
  readonly view: QuestionView;
  /** The product passes none: the card says its own. */
  readonly words: QuestionWords | undefined;
  readonly onChange: (word: string, isAllowed: boolean) => void;
  readonly onAnswer: () => void;
  readonly onRefuse: () => void;
  readonly onClose: () => void;
  /** A press on a part of the card that is no control: it can be dragged by it. */
  readonly onMove: () => void;
}

//
// Style.
//

const Panel = tiwi(Column)`
  w-96
  max-w-full
  max-h-full
  py-5
  gap-3
  rounded-[20px]
  corner-continuous
  bg-chrome
  translucent:bg-material
  text-primary
  border-hairline
  border-line-2
  shadow-dialog
`;

const Inside = tiwi(Column)`
  gap-3
  shrink
  min-h-0
`;

const Title = tiwi.text`
  shrink-0
  mx-5
  text-xl
  font-semibold
  truncate-fade
`;

const Identity = tiwi(Row)`
  items-center
  gap-3
  shrink-0
  mx-5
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

// One line each: the texts in them are strangers'.
const Fact = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  truncate-fade
`;

const Note = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  whitespace-normal
`;

const Nothing = tiwi.text`
  shrink-0
  mx-5
  text-xs
  text-secondary
  whitespace-normal
`;

const Line = tiwi.text`
  shrink-0
  mx-5
  text-xs
  whitespace-normal
`;

// The switches scroll when the screen is too low; what is above and below them stays in sight.
const Middle = tiwi.scroll`
  flex
  flex-col
  shrink
  min-h-0
  px-5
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
  mx-5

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
  const { view, words, onChange, onAnswer, onRefuse, onClose, onMove } = props;
  const { question, isAsked, reached, isDefault, allowed, isFailed } = view;
  const { id, name: givenName, nameFrom, source: givenSource, maker, publisher: givenPublisher, risks, kind, isRunning, permissions } = question;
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
  const [name, source] = [plain(givenName), plain(givenSource)];
  const publisher = givenPublisher === undefined ? undefined : plain(givenPublisher);
  const hasNote = isRunning && allowed.has("files");
  const appId = plain(id);
  const isIdShown = nameFrom === "app" && givenName !== id;
  const failure = t`Not saved. Try again.`;
  // For who hears the card: with a description a screen reader says that and none of the card's texts, and
  // without one it leaves out the short ones, the app's name too. So all of them are in it, a sentence each.
  // The name is the app's own text: it is last, after words that say so, and nothing of ours comes after it.
  // A screen reader says it all again when it changes: so the note, which comes and goes, has no role.
  const heard = [
    ...(isFailed ? [String(failure)] : []),
    ...riskLines(risks, false).map(({ text }) => String(text)),
    ...(givenSource !== "" ? [t.string`From ${source}.`] : []),
    ...(publisher !== undefined ? [t.string`Published by ${publisher}, confirmed.`] : []),
    ...(publisher === undefined && maker === "confirmed" ? [t.string`Publisher confirmed.`] : []),
    ...(permissions.length ? [] : [t.string`Asks for no permissions.`]),
    ...(isIdShown ? [t.string`Its ID is ${appId}.`] : []),
    ...(hasNote ? [t.string`This app can use your files the next time you open it.`] : []),
    t.string`The app calls itself ${name}.`,
  ].join(" ").replace(/[\u2068\u2069]/g, "");
  const title = words?.title ?? (isUpdate ? t`This App Asks for More` : t`Open This App?`);

  return (
    <Panel isWindowMaterial role="dialog" aria-label={title} aria-description={heard} testID="question-card" takesPointer keys={["Escape"]} onKeyDown={onClose}
      // The library gives a press to the innermost that listens: a control keeps its own.
      onTrack={e => e.phase === "down" ? onMove() : undefined}>
      {isTakingFocus ? <Stop role="none" focusable onFocus={() => void (last.current && native.focusFirst(last.current))} /> : undefined}
      <Inside ref={inside} role="none">
        <Title role="heading">{title}</Title>
        <Identity role="none">
          <AppIcon icon={icon} size={48} />
          <Names role="group">
            <Name>{name}</Name>
            {givenSource !== "" ? <Fact><Tr>From {source}</Tr></Fact> : undefined}
            {publisher !== undefined ? <Fact><Tr>Published by {publisher}, confirmed</Tr></Fact> : undefined}
            {publisher === undefined && maker === "confirmed" ? <Fact><Tr>Publisher confirmed</Tr></Fact> : undefined}
            {isIdShown ? <Fact>{appId}</Fact> : undefined}
          </Names>
        </Identity>
        {words?.line !== undefined ? <Line>{words.line}</Line> : undefined}
        <RiskWarning risks={risks} isAlone={false} isInset />
        {permissions.length ? (
          <Middle testID="question-middle">
            <AskedList title={words?.heading} permissions={permissions} allowed={allowed} onChange={onChange} />
            {hasNote ? <Note><Tr>{name} can use your files the next time you open it.</Tr></Note> : undefined}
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
