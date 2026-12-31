// A new window for a readable folder when saving the window failed (D561).
import type { FC } from "react";
import { Dialog } from "@rouge-kit/components";
import { t, type Text } from "@rouge-kit/intl";

//
// Props.
//

interface WindowStorageDialogProps {
  readonly folder: Text;
  readonly reason: "noRoom" | "inUse";
  readonly retry: "ready" | "trying" | "failed";
  readonly testID: string;
  readonly onOpenTemporary: () => void;
  readonly onRetry: () => void;
  readonly onCancel: () => void;
}

//
// Component.
//

export const WindowStorageDialog: FC<WindowStorageDialogProps> = props => {
  const { folder, reason, retry, testID, onOpenTemporary, onRetry, onCancel } = props;
  const isRetrying = retry === "trying";

  return (
    <Dialog
      title={retry === "failed" ? t`Still Can’t Save This Window` : t`Can’t Save This Window`}
      description={reason === "noRoom"
        ? t`There’s no space left. Open “${folder}” in a temporary window to make room. Files won’t remember the folder or layout. Changes to your files still apply.`
        : t`Storage is busy. Retry in a moment or open “${folder}” in a temporary window. Files won’t remember the folder or layout. Changes to your files still apply.`}
      confirmLabel={isRetrying ? t`Retrying…` : t`Retry`}
      isConfirmDisabled={isRetrying}
      isWide
      alternate={{ label: t`Open Temporary Window`, onPress: onOpenTemporary }}
      testID={testID}
      onConfirm={onRetry}
      onCancel={onCancel}
    />
  );
};
