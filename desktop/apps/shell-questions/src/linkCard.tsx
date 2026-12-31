// The question whether an app may be linked to a development environment (T2357), and once it is,
// what to do next: the card of an app's first start (questionCard.tsx) with an icon, the sentence of
// D457, the environments where there are several, and two buttons. Neither is the default. Closing it,
// by Escape or the button at its corner, is no answer.
import { useEffect, useRef, type FC } from "react";
import { AppIcon, Button, Column, IconButton, RadioGroup, Row } from "@rouge-kit/components";
import { x } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { LinkFailure } from "./linkFlow.ts";
import type { LinkQuestion } from "./useLinkQuestion.ts";

//
// Props.
//

interface LinkCardProps {
  readonly question: LinkQuestion;
  /** What a made link says where the app has no window. While T2971's words are being chosen: the
   *  program passes "today", the canvas shows all three, and the two that lose go with this prop. */
  readonly closedDesign: "today" | "proposed" | "alternative";
  readonly onOpen: () => void;
  readonly onChoose: (environment: string) => void;
  readonly onLink: () => void;
  readonly onRefuse: () => void;
  readonly onClose: () => void;
  readonly onStartAgain: () => void;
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

const Head = tiwi(Row)`
  items-center
  gap-3
  shrink-0
  mx-5
`;

const Title = tiwi.text`
  flex-1
  min-w-0
  text-xl
  font-semibold
  whitespace-normal
`;

// The sentences and the choice scroll when the screen is too low; the buttons stay in sight.
const Middle = tiwi.scroll`
  flex
  flex-col
  shrink
  min-h-0
  px-5
  gap-3
  scroll-fade
  scroll-fade-min-0
`;

const Said = tiwi(Row)`
  items-start
  gap-3
`;

const Sentences = tiwi(Column)`
  flex-1
  min-w-0
  gap-2
`;

const Sentence = tiwi.text`
  text-xs
  leading-[19px]
  whitespace-normal
`;

const Failed = tiwi.text`
  shrink-0
  mx-5
  text-xs
  text-danger
  whitespace-normal
`;

const Actions = tiwi(Row)`
  flex-wrap
  justify-end
  shrink-0
  gap-2
  mx-5
`;

// Tab stays inside, as in the library's modal dialog: a stop before the first control and one after
// the last, each sending the focus to the other end.
const Stop = tiwi.view`
  absolute
  size-px
`;

// The buttons' own box, for the focus to be sent to.
const Last = tiwi.view`
  flex
`;

//
// Component.
//

export const LinkCard: FC<LinkCardProps> = props => {
  const { question, closedDesign, onOpen, onChoose, onLink, onRefuse, onClose, onStartAgain, onMove } = props;
  const { appName, icon, stage, environments, chosen, isOpen, failure, reached } = question;
  const inside = useRef<HostNode>(null);
  const last = useRef<HostNode>(null);
  useEffect(() => {
    if (reached > 0 && inside.current) {
      void native.focusFirst(inside.current);
    }
  }, [reached]);
  const isLinked = stage === "linked";
  const environment = chosen.name;
  const title = isLinked ? t`Linked` : t`Link to an Environment?`;
  const isOpenOffered = isLinked && !isOpen && closedDesign !== "today";
  const closedSentence = closedDesign === "proposed"
    ? t.string`${appName} gets the folders of ${environment} when it opens.`
    : t.string`${appName} is not open. It gets the folders of ${environment} when you open it.`;
  const sentences = isLinked
    ? isOpenOffered ? [closedSentence] : [
        t.string`Run the command again.`,
        ...(isOpen ? [t.string`${appName} gets the folders of ${environment} when it starts again.`] : []),
      ]
    : [t.string`${appName} can read and change everything in ${environment}, including what you type in its terminals.`];
  const failures: Readonly<Record<LinkFailure, string>> = {
    notSaved: t.string`Not saved. Try again.`,
    notLinked: t.string`It could not be linked.`,
    notKnown: t.string`It may not have been saved. Try again.`,
    noEnvironment: t.string`That environment is no longer there.`,
  };

  return (
    <Panel isWindowMaterial role="dialog" aria-label={[String(title), ...sentences].join("\n")} testID="link-card" takesPointer keys={["Escape"]} onKeyDown={onClose}
      // The library gives a press to the innermost that listens: a control keeps its own.
      onTrack={e => e.phase === "down" ? onMove() : undefined}>
      {reached > 0 ? <Stop role="none" focusable onFocus={() => void (last.current && native.focusFirst(last.current))} /> : undefined}
      <Inside ref={inside} role="none">
        <Head role="none">
          <Title role="heading">{title}</Title>
          <IconButton label={t`Close`} icon={x} size="small" isBare testID="link-close" onPress={onClose} />
        </Head>
        <Middle testID="link-middle">
          <Said role="none">
            <AppIcon icon={icon} size={48} />
            <Sentences role="group">
              {sentences.map((sentence, i) => <Sentence key={i} testID={`link-sentence-${i}`}>{sentence}</Sentence>)}
            </Sentences>
          </Said>
          {!isLinked && environments.length > 1 ? (
            <RadioGroup label={t`Environment`} options={environments.map(({ id, name }) => ({ value: id, label: name }))} value={chosen.id} testID="link-environments" onChange={onChoose} />
          ) : undefined}
        </Middle>
        {failure ? <Failed role="alert" testID="link-failed">{failures[failure]}</Failed> : undefined}
        <Last ref={last} role="none">
          <Actions role="none" className="flex-1">
            {isLinked ? (
              isOpen ? (
                <>
                  <Button size="large" testID="link-later" onPress={onClose}>{t`Not Now`}</Button>
                  <Button size="large" testID="link-start-again" onPress={onStartAgain}>{t`Start Again`}</Button>
                </>
              ) : isOpenOffered ? (
                <>
                  <Button size="large" testID="link-done" onPress={onClose}>{closedDesign === "proposed" ? t`Done` : t`Not Now`}</Button>
                  <Button size="large" testID="link-open" onPress={onOpen}>{t`Open ${appName}`}</Button>
                </>
              ) : <Button size="large" testID="link-done" onPress={onClose}>{t`Done`}</Button>
            ) : (
              <>
                <Button size="large" testID="link-refuse" onPress={onRefuse}>{t`Don’t Link`}</Button>
                <Button size="large" testID="link-confirm" onPress={onLink}>{t`Link`}</Button>
              </>
            )}
          </Actions>
        </Last>
      </Inside>
      {reached > 0 ? <Stop role="none" focusable onFocus={() => void (inside.current && native.focusFirst(inside.current))} /> : undefined}
    </Panel>
  );
};
