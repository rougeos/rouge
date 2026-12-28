// One thing the app wants now, which nobody asked for by opening it: a notice with two buttons and no
// switch. It never takes the keyboard by itself.
import type { FC } from "react";
import { AppIcon, Button, Column, Icon, Row } from "@rouge-kit/components";
import { appWindow } from "@rouge-kit/icons";
import { Tr, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { apps, useSystemValue } from "@rouge-kit/system";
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
  gap-1
`;

const Title = tiwi.text`
  text-xs
  font-semibold
  whitespace-normal
`;

const Reason = tiwi.text`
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
  const { question, isFailed } = view;
  const { id, name, risks, permissions } = question;
  const installed = useSystemValue(apps.names);
  const word = permissions[0]?.word;
  const reason = permissions[0]?.reason;
  const title = word === "microphone" ? t.string`${name} wants to record sound with the microphone` : t.string`${name} asks for more`;

  return (
    <Card role="dialog" aria-label={title} testID="question-card" takesPointer keys={["Escape"]} onKeyDown={onClose}>
      <AppIcon icon={installed.kind === "value" ? installed.value.icons.get(id) : undefined} size={32}
        standIn={<Picture role="none"><Icon icon={appWindow} size={24} stroke={1.5} /></Picture>} />
      <Words role="none">
        <Title>{title}</Title>
        {reason !== undefined ? <Reason><Tr>“{reason}”</Tr></Reason> : undefined}
        {risks.length ? (
          <RiskWarning isInset={false}>
            {risks.includes("maker-not-confirmed") ? <Tr>The publisher of this app isn’t confirmed.</Tr>
              : risks.includes("unknown-source") ? <Tr>Where this app comes from isn’t known.</Tr>
              : <Tr>Allow this only if you trust the app.</Tr>}
          </RiskWarning>
        ) : undefined}
        {isFailed ? <Failed role="alert"><Tr>Not saved. Try again.</Tr></Failed> : undefined}
        <Actions role="none">
          <Button size="small" testID="question-close" onPress={onRefuse}>{t`Don’t Allow`}</Button>
          <Button size="small" testID="question-answer" onPress={onAnswer}>{t`Allow`}</Button>
        </Actions>
      </Words>
    </Card>
  );
};
