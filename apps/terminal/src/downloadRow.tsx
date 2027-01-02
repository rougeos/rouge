// T2872. An environment's row while the image for its first shell is downloaded, or after that failed.
import type { FC } from "react";
import { Button, SectionRow, Spinner } from "@rouge-kit/components";
import { formatSize, select, t } from "@rouge-kit/intl";
import { isolated } from "@rouge-kit/system";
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
  // Only what the service says. The total is of the parts known so far, so it can grow.
  const done = received === undefined ? undefined : formatSize(received);
  const size = total === undefined ? undefined : formatSize(total);
  const value = done === undefined ? undefined
    : size === undefined ? t`${done} downloaded` : t`${done} of about ${size}`;
  const detail = download.state === "fetching" ? t`Downloading…` : t`${select(download.reason, {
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
          isImmediate testID="terminal-download" />
      )}
    </SectionRow>
  );
};
