// One thing the app wants now, which nobody asked for by opening it: a notice with two buttons and no
// switch. It never takes the keyboard by itself.
import type { FC } from "react";
import { AppIcon, Button, Column, Icon, Row } from "@rouge-kit/components";
import { appWindow } from "@rouge-kit/icons";
import { Tr, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { apps, useSystemValue } from "@rouge-kit/system";
import { plain, quoted } from "./plainText.ts";
import type { QuestionView } from "./questionFlow.ts";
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
  bg-material
  backdrop-material
  border-hairline
  border-line-2
  shadow-dialog
  text-primary
`;

const Picture = tiwi.view`
  flex
  items-center
  justify-center
  shrink-0
  size-8
  text-secondary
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
  const { question, isFailed } = view;
  const { id, name: givenName, risks, permissions } = question;
  const installed = useSystemValue(apps.names);
  const name = plain(givenName);
  const given = permissions[0]?.reason;
  const reason = given === undefined ? undefined : quoted(given);
  // (The flow asks alone about the microphone only.)
  const title = t.string`${name} wants to record sound with the microphone`;

  return (
    <Card role="dialog" aria-label={title} testID="question-card" takesPointer keys={["Escape"]} onKeyDown={onClose}>
      <AppIcon icon={installed.kind === "value" ? installed.value.icons.get(id) : undefined} size={32}
        standIn={<Picture role="none"><Icon icon={appWindow} size={24} stroke={1.5} /></Picture>} />
      <Words role="none">
        <Title>{title}</Title>
        {reason !== undefined ? <Reason><Tr>“{reason}”</Tr></Reason> : undefined}
        <RiskWarning risks={risks} isAlone isInset={false} />
        {isFailed ? <Failed role="alert" testID="question-failed"><Tr>Not saved. Try again.</Tr></Failed> : undefined}
        <Actions role="none">
          <Button size="small" testID="question-close" onPress={onRefuse}>{t`Don’t Allow`}</Button>
          <Button size="small" testID="question-answer" onPress={onAnswer}>{t`Allow`}</Button>
        </Actions>
      </Words>
    </Card>
  );
};
