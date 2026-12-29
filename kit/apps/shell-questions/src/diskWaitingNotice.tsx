// While apps that were asked to quit for an eject still have windows (T111): a notice in the corner,
// with no dimming and no keyboard, as a dialog here would cover the very question that such an app asks
// about its unsaved work.
import type { FC } from "react";
import { Button, Column, Row } from "@rouge-kit/components";
import { t, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface DiskWaitingNoticeProps {
  readonly disk: string;
  /** Those still waited for, by name. */
  readonly apps: readonly string[];
  readonly onCancel: () => void;
}

//
// Style.
//

const Card = tiwi(Column)`
  gap-1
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

const Title = tiwi.text`
  text-xs
  font-semibold
  whitespace-normal
  line-clamp-3
`;

const Detail = tiwi.text`
  text-[12px]
  leading-[16px]
  text-secondary
  whitespace-normal
`;

const Actions = tiwi(Row)`
  justify-end
  pt-1
`;

//
// Component.
//

export const DiskWaitingNotice: FC<DiskWaitingNoticeProps> = props => {
  const { disk, apps, onCancel } = props;
  const app = apps[0] ?? "";
  const title: Text = apps.length === 1 ? t`Waiting for ${app} to quit` : t`Waiting for apps to quit`;
  const detail = t`“${disk}” will then be ejected.`;

  return (
    <Card isWindowMaterial role="dialog" aria-label={title} aria-description={detail} testID="disk-waiting" takesPointer keys={["Escape"]} onKeyDown={onCancel}>
      <Title>{title}</Title>
      <Detail>{detail}</Detail>
      <Actions role="none">
        <Button size="small" testID="disk-waiting-cancel" onPress={onCancel}>{t`Cancel`}</Button>
      </Actions>
    </Card>
  );
};
