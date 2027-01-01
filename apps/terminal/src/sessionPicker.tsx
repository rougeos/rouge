import type { FC } from "react";
import { Button, Column, IconButton, Row, Section, SectionRow } from "@rouge-kit/components";
import { refreshCw } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { isolated } from "@rouge-kit/system";
import { downloadedSize } from "./downloadedSize.ts";
import { DownloadRow } from "./downloadRow.tsx";
import { FAILURES, type Download, type SessionsController } from "./useSessions.ts";

//
// Props.
//

interface SessionPickerProps {
  readonly environments: SessionsController["environments"];
  readonly download: Download | undefined;
  readonly isBusy: boolean;
  readonly canCreate: boolean;
  readonly hasError: boolean;
  readonly hasSessions: boolean;
  /** Left out where the system does not say. */
  readonly isDeveloperModeOn?: boolean;
  readonly onRefresh: () => void;
  readonly onStart: (environment: string) => void;
}

//
// Style.
//

const Scroll = tiwi.scroll`
  grow
  min-h-0
  w-full
`;

const Choices = tiwi(Column)`
  w-full
  max-w-[572px]
  self-center
  px-6
  py-6
  gap-section
`;

const Heading = tiwi(Row)`
  items-center
  gap-3
`;

const Title = tiwi.text`
  text-lg
  font-semibold
  text-primary
  grow
  shrink
`;

//
// Component.
//

export const SessionPicker: FC<SessionPickerProps> = props => {
  const { environments, download, isBusy, canCreate, hasError, hasSessions, isDeveloperModeOn, onRefresh, onStart } =
    props;
  const downloading = download?.state === "fetching" ? environments.find(item => item.id === download.environment) : undefined;
  const path = downloading?.folders?.[0]?.split("/").findLast(part => part);
  const folder = path && isolated(path);
  const note = !downloading ? undefined : folder
    ? t`Your shell will open in ${folder} when the download finishes.`
    : t`Your shell will open when the download finishes.`;
  return (
    <Scroll role="none">
      <Choices role="none">
        <Heading role="none">
          <Title role="heading"><Tr>Development Environments</Tr></Title>
          <IconButton label={t`Refresh Sessions`} icon={refreshCw} isDisabled={isBusy} testID="terminal-refresh" onPress={onRefresh} />
        </Heading>
        <Section note={note}>
          {isBusy ? (
            <SectionRow label={t`Checking development environments…`} isStatus testID="terminal-loading" />
          ) : hasSessions ? (
            <SectionRow label={t`Choose a running session from the menu in the toolbar.`} isStatus />
          ) : !hasError && !environments.length ? (
            <SectionRow label={t`No development environments found.`}
              detail={isDeveloperModeOn ? t`Add one in Settings → Environments.`
                : t`You need an administrator account. In Settings → Account, check that Developer Mode is on for your account.`}
              isStatus testID="terminal-empty" />
          ) : undefined}
          {environments.map(environment => {
            if (download?.environment === environment.id) {
              return (
                <DownloadRow key={environment.id} environment={environment.name} download={download}
                  canRetry={canCreate} onRetry={() => onStart(environment.id)} />
              );
            }
            const { setup } = environment;
            // A download that failed by itself looks as one that a press waited for.
            if (setup?.kind === "failed") {
              return (
                <DownloadRow key={environment.id} environment={environment.name}
                  download={{ environment: environment.id, state: "failed", reason: FAILURES[setup.reason] }}
                  canRetry={canCreate} onRetry={() => onStart(environment.id)} />
              );
            }
            const isStopped = environment.state === "stopped";
            const isFetching = setup?.kind === "fetching";
            const detail = setup?.kind === "fetching"
              ? setup.isWaitingForNetwork ? t`Waiting for the network…` : t`Downloading…`
              : setup?.kind === "waiting" && setup.isMetered ? t`To save data, waits for another network.`
              : environment.needsDownload ? t`The first shell needs a download.`
              : isStopped ? t`Stopped` : t`Running`;
            return (
              <SectionRow key={environment.id} label={isolated(environment.name)} detail={detail} isStatus={isFetching}
                value={isFetching ? downloadedSize(setup.received, setup.total) : undefined}
                testID={`terminal-environment-${environment.id}`}>
                <Button isDisabled={!canCreate} label={isStopped
                  ? t`Start ${environment.name} and open a shell` : t`New shell in ${environment.name}`}
                  testID={`terminal-new-${environment.id}`} onPress={() => onStart(environment.id)}>
                  {isStopped ? t`Start and Open Shell` : t`New Shell`}
                </Button>
              </SectionRow>
            );
          })}
        </Section>
      </Choices>
    </Scroll>
  );
};
