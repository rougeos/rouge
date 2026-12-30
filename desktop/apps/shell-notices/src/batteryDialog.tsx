// The nearly empty battery as a question in the middle of the screen, the second look the owner is
// shown beside the banner (T2684). It comes by itself, so its button takes a press only once it has
// been seen (Dialog's `isUnasked`).
import type { FC } from "react";
import { Dialog } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import type { NoticeView } from "./noticeView.ts";

//
// Props.
//

interface BatteryDialogProps {
  readonly notice: NoticeView;
  readonly onClose: () => void;
}

//
// Component.
//

export const BatteryDialog: FC<BatteryDialogProps> = props => {
  const { notice, onClose } = props;

  return <Dialog title={t`Battery Is Almost Empty`} description={notice.body} isUnasked hasOwnSurface testID="battery-dialog" onConfirm={onClose} />;
};
