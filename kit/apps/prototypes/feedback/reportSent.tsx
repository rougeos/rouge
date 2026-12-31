// What the report's window says after Send (T1902): sent, or kept until there is a network.
import type { FC } from "react";
import { Button, Column, Icon } from "@rouge-kit/components";
import { circleCheck, cloudOff } from "@rouge-kit/icons";
import { Tr, t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface ReportSentProps {
  readonly isKept: boolean;
  readonly testID: string;
  readonly onDone: () => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  grow
  items-center
  justify-center
  gap-2
  px-4
  text-secondary
`;

const Title = tiwi.text`
  text-xl
  font-semibold
  text-primary
`;

const Body = tiwi.text`
  w-[360px]
  text-sm
  text-center
  whitespace-normal
`;

//
// Component.
//

export const ReportSent: FC<ReportSentProps> = props => {
  const { isKept, testID, onDone } = props;

  return (
    <Layout role="status" testID={testID}>
      <Icon icon={isKept ? cloudOff : circleCheck} size={32} stroke={1.5} />
      <Title>{isKept ? t`Kept for Later` : t`Sent`}</Title>
      <Body>
        {isKept
          ? <Tr>There is no network. Your report will be sent when you are back online.</Tr>
          : <Tr>Thank you. If you left an address, an answer goes there.</Tr>}
      </Body>
      <Button isDefault testID={`${testID}-done`} onPress={onDone}>{t`Done`}</Button>
    </Layout>
  );
};
