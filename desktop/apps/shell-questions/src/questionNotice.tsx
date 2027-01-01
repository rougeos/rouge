// One thing the app wants now, which nobody asked for by opening it: a notice with two buttons and no
// switch. It never takes the keyboard by itself.
import { useEffect, useRef, type FC } from "react";
import { AppIcon, Button, Column, Row } from "@rouge-kit/components";
import { Tr, t } from "@rouge-kit/intl";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { apps, useSystemValue } from "@rouge-kit/system";
import { asker, plain, quoted } from "@rouge-kit/open-with/plain-text";
import type { QuestionView } from "./questionFlow.ts";
import { riskLines } from "./riskLines.ts";
import { RiskWarning } from "./riskWarning.tsx";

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
  const installed = useSystemValue(apps.names);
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
  // (The flow asks alone about the microphone only.)
  const title = t.string`${name} wants to record sound with the microphone`;
  const failure = t`Not saved. Try again.`;
  // What is heard has the card's order (questionCard.tsx): the app's own words last.
  const why = given === undefined ? undefined : plain(given);
  const heard = [
    ...(isFailed ? [String(failure)] : []),
    ...riskLines(risks, true).map(({ text }) => String(text)),
    t.string`An app wants to record sound with the microphone.`,
    why === undefined ? (isId ? t.string`Its ID is ${appId}.` : t.string`The app calls itself ${name}.`) : t.string`The app’s own words, its name and its reason: ${name}. ${why}`,
  ].join(" ").replace(/[\u2068\u2069]/g, "");

  return (
    <Card isWindowMaterial role="dialog" aria-label={t`Allow the Microphone?`} aria-description={heard} testID="question-card" takesPointer keys={["Escape"]} onKeyDown={onClose}>
      <AppIcon icon={installed.kind === "value" ? installed.value.icons.get(id) : undefined} size={32} />
      <Words role="none">
        <Title>{title}</Title>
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
