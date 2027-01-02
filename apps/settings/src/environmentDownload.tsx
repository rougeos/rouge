// The row under an environment's name while its first download runs or waits, or after it failed
// (T2987, T3155).
import type { FC } from "react";
import { Button, SectionRow, Spinner } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import type { EnvironmentSetup } from "@rouge-kit/system/environments";
import { downloadedSize, failureReason } from "./environmentWords.ts";

//
// Props.
//

interface EnvironmentDownloadProps {
  readonly name: string;
  readonly setup: Exclude<EnvironmentSetup, { readonly kind: "ready" }>;
  readonly testID: string;
  readonly onDownload: (() => void) | undefined;
}

//
// Style.
//

// SectionRow supplies the layout.

//
// Component.
//

export const EnvironmentDownload: FC<EnvironmentDownloadProps> = (props) => {
  const { name, setup, testID, onDownload } = props;

  if (setup.kind === "fetching") {
    const { received, total, isWaitingForNetwork } = setup;
    return (
      <SectionRow
        label={isWaitingForNetwork ? t`Waiting for the network…` : t`Downloading…`}
        value={downloadedSize(received, total)}
        isAlignedNumber
        isStatus
        testID={testID}
      >
        <Spinner
          size={20}
          tone="accent"
          label={t`Downloading ${name}`}
          isImmediate
          isStill={isWaitingForNetwork}
          value={received !== undefined && total ? Math.min(1, received / total) : undefined}
        />
      </SectionRow>
    );
  }
  return (
    <SectionRow
      label={
        setup.kind === "failed"
          ? t`Download failed`
          : setup.isMetered
            ? t`Waiting for a network without a data limit`
            : t`Not downloaded yet`
      }
      detail={setup.kind === "failed" ? failureReason(setup.reason) : undefined}
      isStatus
      testID={testID}
    >
      {onDownload && (
        <Button testID={`${testID}-button`} onPress={onDownload}>
          {setup.kind === "failed" ? <Tr>Try Again</Tr> : <Tr>Download</Tr>}
        </Button>
      )}
    </SectionRow>
  );
};
