// One thing the app wants now, which nobody asked for by opening it: a notice with two buttons and no
// switch. It never takes the keyboard by itself.
import { useEffect, useRef, type FC } from "react";
import { AppIcon, Button, Column, Row } from "@rouge-kit/components";
import { Tr, t, type Text } from "@rouge-kit/intl";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { asker, plain, quoted } from "./plainText.ts";
import type { QuestionView } from "./questionFlow.ts";
import { riskLines } from "./riskLines.ts";
import { RiskWarning } from "./riskWarning.tsx";
import { useQuestionIcon } from "./useQuestionIcon.ts";

//
// Types.
//

interface AskedWords {
  /** The dialog's name. */
  readonly dialog: Text;
  readonly title: string;
  /** The title as it is heard, without the app's name: that comes last. */
  readonly spoken: string;
  /** A line of the system's under the title, where the title does not say all that a yes gives. */
  readonly line: Text | undefined;
}

//
// Props.
//

interface QuestionNoticeProps {
  readonly view: QuestionView;
  readonly onAnswer: () => void;
  readonly onRefuse: () => void;
  readonly onClose: () => void;
}

//
// Style.
//

const Card = tiwi(Row)`
  items-start
  gap-2.5
  w-[360px]
  max-w-full
  p-3
  rounded-2xl
  corner-continuous
  bg-chrome
  translucent:bg-material
  border-hairline
  border-line-2
  shadow-dialog
  text-primary
`;

const Words = tiwi(Column)`
  flex-1
  min-w-0
  gap-1
`;

const Title = tiwi.text`
  text-xs
  font-semibold
  whitespace-normal
  line-clamp-3
`;

const Reason = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  whitespace-normal
  line-clamp-3
`;

// The system's own words, which are never cut.
const Line = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  whitespace-normal
`;

const Failed = tiwi.text`
  text-xs
  text-danger
  whitespace-normal
`;

const Actions = tiwi(Row)`
  justify-end
  gap-2
  pt-1
`;

//
// Component.
//

export const QuestionNotice: FC<QuestionNoticeProps> = props => {
  const { view, onAnswer, onRefuse, onClose } = props;
  const { question, reached, isFailed } = view;
  const { id, name: givenName, risks, permissions } = question;
  const { icon } = useQuestionIcon(id);
  const buttons = useRef<HostNode>(null);
  useEffect(() => {
    if (reached > 0 && buttons.current) {
      void native.focusFirst(buttons.current);
    }
  }, [reached]);
  const { name, isId } = asker(givenName, id);
  const appId = name;
  const given = permissions[0]?.reason;
  const reason = given === undefined ? undefined : quoted(given);
  // A sketch for `reached` (T2910): the flow still draws the microphone's question alone, until the
  // owner has settled what is asked and when (questionFlow.ts, ALONE_WORDS).
  const words: Readonly<Record<string, AskedWords>> = {
    microphone: {
      dialog: t`Allow the Microphone?`,
      title: t.string`${name} wants to record sound with the microphone`,
      spoken: t.string`An app wants to record sound with the microphone.`,
      line: undefined,
    },
    // In the words of the switch in Settings (T498). The system does not know whether a network is at
    // home: the same holds in a café.
    reached: {
      dialog: t`Allow Devices to Connect?`,
      title: t.string`${name} wants to let any device on your network connect to it`,
      spoken: t.string`An app wants to let any device on your network connect to it.`,
      line: t`This applies even on public Wi-Fi. You can change this in Settings.`,
    },
  };
  const { dialog, title, spoken, line } = words[permissions[0]!.word]!;
  const failure = t`Not saved. Try again.`;
  // What is heard has the card's order (questionCard.tsx): the app's own words last.
  const why = given === undefined ? undefined : plain(given);
  const heard = [
    ...(isFailed ? [String(failure)] : []),
    ...riskLines(risks, true).map(({ text }) => String(text)),
    spoken,
    ...(line === undefined ? [] : [String(line)]),
    why === undefined ? (isId ? t.string`Its ID is ${appId}.` : t.string`The app calls itself ${name}.`) : t.string`The app’s own words, its name and its reason: ${name}. ${why}`,
  ].join(" ").replace(/[\u2068\u2069]/g, "");

  return (
    <Card isWindowMaterial role="dialog" aria-label={dialog} aria-description={heard} testID="question-card" takesPointer keys={["Escape"]} onKeyDown={onClose}>
      <AppIcon icon={icon} size={32} />
      <Words role="none">
        <Title>{title}</Title>
        {line !== undefined ? <Line>{line}</Line> : undefined}
        {reason !== undefined ? <Reason><Tr>“{reason}”</Tr></Reason> : undefined}
        <RiskWarning risks={risks} isAlone isInset={false} />
        {isFailed ? <Failed role="alert" testID="question-failed">{failure}</Failed> : undefined}
        <Actions ref={buttons} role="none">
          <Button size="small" testID="question-close" onPress={onRefuse}>{t`Don’t Allow`}</Button>
          <Button size="small" testID="question-answer" onPress={onAnswer}>{t`Allow`}</Button>
        </Actions>
      </Words>
    </Card>
  );
};
