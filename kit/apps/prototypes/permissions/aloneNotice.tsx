// The later question about one refused permission: a notice with two buttons. It never takes the
// keyboard, and a press counts only once it has been in sight.
import { useEffect, useState, type FC } from "react";
import { Button, Column, Row } from "@rouge-kit/components";
import { tiwi } from "@rouge-kit/style";
import { AppTile } from "./appTile.tsx";
import type { FirstCase } from "./cases.ts";
import type { PermissionStrings } from "./strings.ts";

//
// Constants.
//

const IN_SIGHT = 500;

//
// Props.
//

interface AloneNoticeProps {
  readonly asking: FirstCase;
  readonly text: PermissionStrings;
  readonly testID: string;
  readonly onAnswer: () => void;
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

const Actions = tiwi(Row)`
  justify-end
  gap-2
  pt-1
`;

//
// Component.
//

export const AloneNotice: FC<AloneNoticeProps> = props => {
  const { asking, text, testID, onAnswer } = props;
  const [isInSight, setIsInSight] = useState(false);
  useEffect(() => {
    const wait = setTimeout(() => setIsInSight(true), IN_SIGHT);
    return () => clearTimeout(wait);
  }, []);
  const title = text.wantsMicrophone(asking.name);
  const reason = asking.permissions[0]?.reason;
  const answer = () => {
    if (isInSight) {
      onAnswer();
    }
  };

  return (
    <Card role="status" aria-label={title} testID={testID}>
      <AppTile tile={asking.tile} size={32} />
      <Words role="none">
        <Title>{title}</Title>
        {reason !== undefined ? <Reason>{text.appSays(reason)}</Reason> : undefined}
        <Actions role="none">
          <Button size="small" testID={`${testID}-no`} onPress={answer}>{text.dontAllow}</Button>
          <Button size="small" testID={`${testID}-yes`} onPress={answer}>{text.allow}</Button>
        </Actions>
      </Words>
    </Card>
  );
};
