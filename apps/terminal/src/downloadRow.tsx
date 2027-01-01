// T2872. An environment's row while the image for its first shell is downloaded, or after that failed.
import type { FC } from "react";
import { Button, SectionRow, Spinner } from "@rouge-kit/components";
import { select, t } from "@rouge-kit/intl";
import { isolated } from "@rouge-kit/system";
import { downloadedSize } from "./downloadedSize.ts";
import type { Download } from "./useSessions.ts";

//
// Props.
//

interface DownloadRowProps {
  readonly environment: string;
  readonly download: Download;
  readonly canRetry: boolean;
  readonly onRetry: () => void;
}

//
// Component.
//

export const DownloadRow: FC<DownloadRowProps> = props => {
  const { environment, download, canRetry, onRetry } = props;
  const hasFailed = download.state === "failed";
  const name = isolated(environment);
  const received = download.state === "fetching" ? download.received : undefined;
  const total = download.state === "fetching" ? download.total : undefined;
  const isWaitingForNetwork = download.state === "fetching" && download.isWaitingForNetwork;
  const value = downloadedSize(received, total);
  const detail = isWaitingForNetwork ? t`Waiting for the network…`
    : download.state === "fetching" ? t`Downloading…` : t`${select(download.reason, {
    network: "Can’t reach the download server. Check your internet connection.",
    disk: "Your disk is full. Free up some space and try again.",
    interrupted: "The download was interrupted. Try again to finish setup.",
    unavailable: "This download isn’t available right now. Try again later.",
    other: "The download failed. Try again later.",
  })}`;

  return (
    <SectionRow label={name} detail={detail} value={value} isWarning={hasFailed} isStatus
      testID="terminal-download-row">
      {hasFailed ? (
        <Button isDisabled={!canRetry} label={t`Retry download for ${name}`} testID="terminal-retry" onPress={onRetry}>
          {t`Retry`}
        </Button>
      ) : (
        <Spinner size={20} tone="accent" label={t`Downloading ${name}`}
          value={received !== undefined && total ? Math.min(1, received / total) : undefined}
          isImmediate isStill={isWaitingForNetwork} testID="terminal-download" />
      )}
    </SectionRow>
  );
};
