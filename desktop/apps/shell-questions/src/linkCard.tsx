// The question whether an app may be linked to a development environment (T2357), and once it is,
// what to do next: the card of an app's first start (questionCard.tsx) with an icon, the sentence of
// D457, the environments where there are several, and two buttons. Neither is the default. Closing it,
// by Escape or the button at its corner, is no answer.
// It is also the card of an app that was opened and needs an environment to work (D585): then the title
// says what it needs, and it has no button at its corner, as one of its own closes it.
import { useEffect, useRef, type FC } from "react";
import { AppIcon, Button, Column, IconButton, RadioGroup, Row } from "@rouge-kit/components";
import { x } from "@rouge-kit/icons";
import { t, type Text } from "@rouge-kit/intl";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import type { SetupFailure } from "@rouge-kit/system/environments";
import type { LinkFailure } from "./linkFlow.ts";
import type { LinkQuestion } from "./useLinkQuestion.ts";

//
// Props.
//

interface LinkCardProps {
  readonly question: LinkQuestion;
  readonly onChoose: (environment: string) => void;
  readonly onLink: () => void;
  readonly onRefuse: () => void;
  readonly onClose: () => void;
  readonly onStartAgain: () => void;
  readonly onOpenSettings: () => void;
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
  const { question, onChoose, onLink, onRefuse, onClose, onStartAgain, onOpenSettings, onMove } = props;
  const { appName, icon, stage, environments, chosen, download, isOpen, failure, isSettingsOffered, isAdministrator, isAsked, reached } = question;
  const inside = useRef<HostNode>(null);
  const last = useRef<HostNode>(null);
  const isTakingFocus = isAsked === true || reached > 0;
  useEffect(() => {
    if (isTakingFocus && inside.current) {
      void native.focusFirst(inside.current);
    }
  }, [isAsked, reached]);
  const isLinked = stage === "linked";
  const isAtStart = !isLinked && stage !== "asking";
  const hasChoice = stage === "asking" || stage === "needed";
  const environment = chosen?.name ?? "";
  const grants = t.string`${appName} can read and change everything in “${environment}”, including what you type in its terminals.`;
  // Why the last download did not finish, where that is known.
  const reasons: Readonly<Record<SetupFailure, string | undefined>> = {
    noNetwork: t.string`There was no network.`,
    diskFull: t.string`There was not enough space.`,
    notFound: t.string`The image was not found.`,
    broken: t.string`The image was damaged.`,
    failed: undefined,
  };
  const reason = download?.reason && reasons[download.reason];
  const state = download && {
    waiting: t.string`“${environment}” is downloaded first. ${appName} opens right away, and its commands wait until then.`,
    fetching: t.string`“${environment}” is still downloading. ${appName} opens right away, and its commands wait until then.`,
    failed: t.string`“${environment}” could not be downloaded last time and is tried again. ${appName} opens right away, and its commands wait until then.`,
  }[download.state];
  const downloads = state ? [state, ...(reason ? [reason] : []), ...(download?.isMetered ? [t.string`This connection is metered, so the download uses data.`] : [])] : [];
  const words: Readonly<Record<LinkQuestion["stage"], { readonly title: Text; readonly sentences: readonly string[] }>> = {
    asking: { title: t`Link to an Environment?`, sentences: [grants] },
    linked: {
      title: t`Linked`,
      sentences: [
        t.string`Run the command again.`,
        ...(isOpen ? [t.string`${appName} gets the folders of “${environment}” when it starts again.`] : []),
      ],
    },
    needed: { title: t`This App Needs an Environment`, sentences: [t.string`${appName} needs a development environment to work. It opens once it is linked to one.`, grants, ...downloads] },
    noEnvironment: { title: t`This App Needs an Environment`, sentences: [t.string`${appName} needs a development environment to work.`, t.string`There is none yet. You can make one in Settings.`] },
    noDevMode: {
      title: t`This App Needs Developer Mode`,
      sentences: [t.string`${appName} runs commands on the computer, and that needs Developer Mode.`, isAdministrator ? t.string`You can turn it on in Settings.` : t.string`An administrator can turn it on in Settings.`],
    },
  };
  const { title, sentences } = words[stage];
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
      {isTakingFocus ? <Stop role="none" focusable onFocus={() => void (last.current && native.focusFirst(last.current))} /> : undefined}
      <Inside ref={inside} role="none">
        <Head role="none">
          <Title role="heading">{title}</Title>
          {isAtStart ? undefined : <IconButton label={t`Close`} icon={x} size="small" isBare testID="link-close" onPress={onClose} />}
        </Head>
        <Middle testID="link-middle">
          <Said role="none">
            <AppIcon icon={icon} size={48} />
            <Sentences role="group">
              {sentences.map((sentence, i) => <Sentence key={i} testID={`link-sentence-${i}`}>{sentence}</Sentence>)}
            </Sentences>
          </Said>
          {hasChoice && chosen && environments.length > 1 ? (
            <RadioGroup label={t`Environment`} options={environments.map(({ id, name }) => ({ value: id, label: name }))} value={chosen.id} testID="link-environments" onChange={onChoose} />
          ) : undefined}
        </Middle>
        {failure ? <Failed role="alert" testID="link-failed">{failures[failure]}</Failed> : undefined}
        <Last ref={last} role="none">
          <Actions role="none" className="flex-1">
            {stage === "needed" ? (
              <>
                <Button size="large" testID="link-refuse" onPress={onRefuse}>{t`Don’t Open`}</Button>
                <Button size="large" testID="link-confirm" onPress={onLink}>{t`Link`}</Button>
              </>
            ) : isAtStart ? (
              <>
                <Button size="large" testID="link-done" onPress={onClose}>{t`Close`}</Button>
                {isSettingsOffered ? <Button size="large" testID="link-settings" onPress={onOpenSettings}>{t`Open Settings`}</Button> : undefined}
              </>
            ) : isLinked ? (
              isOpen ? (
                <>
                  <Button size="large" testID="link-later" onPress={onClose}>{t`Not Now`}</Button>
                  <Button size="large" testID="link-start-again" onPress={onStartAgain}>{t`Start Again`}</Button>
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
      {isTakingFocus ? <Stop role="none" focusable onFocus={() => void (inside.current && native.focusFirst(inside.current))} /> : undefined}
    </Panel>
  );
};
