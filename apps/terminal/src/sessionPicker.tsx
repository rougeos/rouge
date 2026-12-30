import type { FC } from "react";
import { Button, Column, IconButton, Row, Section, SectionRow } from "@rouge-kit/components";
import { refreshCw } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { isolated } from "@rouge-kit/system";
import type { newSession, Session } from "./sessions.ts";
import { useSessionPicker } from "./useSessionPicker.ts";

//
// Props.
//

interface SessionPickerProps {
  readonly create?: typeof newSession;
  readonly onOpen: (pair: Session, environment: string, name?: string) => void;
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
  const { create, onOpen } = props;
  const { environments, isLoading, starting, problem, refresh, start, resume } = useSessionPicker(onOpen, create);
  const isBusy = isLoading || starting !== undefined;
  const sessions = environments.flatMap(environment => environment.state === "running"
    ? environment.sessions.map(session => ({ environment, session }))
    : []);
  const notice = problem === "unavailable" ? t`Couldn’t load development environments. Try refreshing the list.`
    : problem === "missing" ? t`That environment or session is no longer available. Refresh to see what’s running.`
    : problem === "failed" ? t`Couldn’t start a shell in this environment.`
    : problem === "uncertain" ? t`The shell may have started. Check the running sessions before starting another.`
    : problem === "uncertainUnavailable" ? t`The shell may have started. Refresh to see which sessions are running.`
    : isLoading ? t`Looking for development environments…`
    : !environments.length ? t`Create a development environment before starting a shell.`
    : undefined;

  return (
    <Scroll role="none">
      <Choices role="none">
        <Heading role="none">
          <Title role="heading"><Tr>Choose a Session</Tr></Title>
          <IconButton label={t`Refresh Sessions`} icon={refreshCw} onPress={refresh} isDisabled={isBusy} />
        </Heading>
        {notice && <Section><SectionRow label={notice} isStatus /></Section>}
        {sessions.length > 0 && (
          <Section title={t`Running Sessions`} note={t`Closing a Terminal window leaves its session running.`}>
            {sessions.map(({ environment, session: { id, name: sessionName } }) => (
              <SectionRow key={JSON.stringify([environment.id, id])}
                label={sessionName ? isolated(sessionName) : t`Shell`} detail={t`Environment · ${environment.name}`}>
                <Button isDisabled={isBusy} label={sessionName
                  ? t`Open ${sessionName} in ${environment.name}` : t`Open shell in ${environment.name}`}
                  onPress={() => resume({ environment: environment.id, session: id })}>
                  <Tr>Open</Tr>
                </Button>
              </SectionRow>
            ))}
          </Section>
        )}
        {environments.length > 0 && (
          <Section title={t`Development Environments`}>
            {environments.map(environment => {
              const isStarting = starting === environment.id;
              const isStopped = environment.state === "stopped";
              return (
                <SectionRow key={environment.id} label={isolated(environment.name)} isStatus={isStarting}
                  detail={isStarting ? t`Starting…` : isStopped ? t`Stopped` : t`Running`}>
                  <Button isDisabled={isBusy} label={isStopped
                    ? t`Start ${environment.name} and open a shell` : t`New shell in ${environment.name}`}
                    onPress={() => start(environment.id, { rows: 24, columns: 80 })}>
                    {isStopped ? t`Start and Open Shell` : t`New Shell`}
                  </Button>
                </SectionRow>
              );
            })}
          </Section>
        )}
      </Choices>
    </Scroll>
  );
};
