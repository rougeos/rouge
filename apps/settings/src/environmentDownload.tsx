// T2987. The environment's page while its software is being downloaded, after that failed, or while
// it is held back. Nothing once it is there, or while nobody has asked for it.
import type { FC } from "react";
import { Button, Section, SectionRow, Spinner } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import type { EnvironmentSetup } from "@rouge-kit/system/environments";
import { downloadedSize, isHeld, isWaitingForNetwork } from "./environmentSetup.ts";

//
// Props.
//

interface EnvironmentDownloadProps {
  readonly name: string;
  readonly setup: EnvironmentSetup;
  readonly isDisabled: boolean;
  readonly testID: string;
  /** Starts the download, on any connection. Nothing is offered without it. */
  readonly onDownload: (() => void) | undefined;
}

//
// Style.
//

// Section and SectionRow supply the layout.

//
// Component.
//

export const EnvironmentDownload: FC<EnvironmentDownloadProps> = props => {
  const { name, setup, isDisabled, testID, onDownload } = props;

  if (setup.kind === "fetching") {
    const { received, total } = setup;
    const isWaiting = isWaitingForNetwork(setup);
    return (
      <Section testID={`${testID}-download`}>
        <SectionRow label={isWaiting ? t`Waiting for the network…` : t`Downloading…`}
          value={downloadedSize(received, total)} isStatus>
          <Spinner size={20} tone="accent" label={t`Downloading ${name}`} isImmediate isStill={isWaiting}
            value={received !== undefined && total ? Math.min(1, received / total) : undefined} />
        </SectionRow>
      </Section>
    );
  }
  if (setup.kind === "failed") {
    const detail = setup.reason === "noNetwork" ? t`Check your internet connection.`
      : setup.reason === "diskFull" ? t`Your disk is full. Free up some space.`
      : setup.reason === "notFound" ? t`It isn’t available right now.` : undefined;
    return (
      <Section testID={`${testID}-download`}>
        <SectionRow label={t`Download failed`} detail={detail} isWarning isStatus>
          {onDownload && <Button isDisabled={isDisabled} testID={`${testID}-retry`} onPress={onDownload}><Tr>Retry</Tr></Button>}
        </SectionRow>
      </Section>
    );
  }
  if (isHeld(setup)) {
    return (
      <Section testID={`${testID}-download`}>
        <SectionRow label={t`Download on hold`} detail={t`To save data, waits for another network.`} isStatus>
          {onDownload && (
            <Button isDisabled={isDisabled} testID={`${testID}-download-anyway`} onPress={onDownload}>
              <Tr>Download Anyway</Tr>
            </Button>
          )}
        </SectionRow>
      </Section>
    );
  }
  return undefined;
};
