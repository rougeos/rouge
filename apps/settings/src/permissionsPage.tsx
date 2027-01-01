import type { FC } from "react";
import { Button, Section, SectionRow, Select, Switch } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import type { AnswersService } from "@rouge-kit/system";
import { FilePermissionRow } from "./filePermissionRow.tsx";
import { useAppPermissions } from "./useAppPermissions.ts";

//
// Props.
//

interface PermissionsPageProps {
  readonly answersService: Pick<AnswersService, "save">;
}

//
// Style.
//

// Permissions use the standard Settings sections and controls.

//
// Component.
//

export const PermissionsPage: FC<PermissionsPageProps> = props => {
  const { answersService } = props;
  const { status, files, identity, microphone, saving, problem, isIncomplete, set, refresh } = useAppPermissions(answersService);
  const isSaving = saving !== undefined;
  const needsRefresh = status === "unavailable" || !!problem || isIncomplete;
  const warning = problem === "changed" ? t`App permissions changed. Check the current setting and try again.`
    : problem === "refused" ? t`Your change couldn’t be saved.`
    : problem === "unknown" ? t`The computer couldn’t confirm your change.`
    : status === "unavailable" ? t`App permissions are unavailable.`
    : t`Some app permissions couldn’t be checked.`;

  const isEmpty = !files.apps.length && !identity.length && !microphone.length;

  return (
    <>
      {files.apps.length > 0 && (
        <Section title={t`Files`} note={t`Changes take effect the next time you open the app.`} testID="settings-files">
          {files.apps.map(app => (
            <FilePermissionRow key={app.id} app={app} isDisabled={isSaving}
              isSaving={saving?.id === app.id && saving.word === "files"}
              onChange={choice => files.set(app.id, choice)} />
          ))}
        </Section>
      )}
      {microphone.length > 0 && (
        <Section title={t`Microphone`} testID="settings-microphone"
          note={t`Turning off access stops microphone input immediately. Some apps may need to restart before they can use the microphone again.`}>
          {microphone.map(({ id, name, state }) => {
            const testID = `settings-microphone-${id}`;
            const isChanging = saving?.id === id && saving.word === "microphone";
            return (
              <SectionRow key={id} label={name} detail={isChanging ? t`Saving…` : name === id ? undefined : id}
                isStatus={isChanging} isLabelOfControl testID={testID}>
                <Switch label={t`Allow ${name} to use the microphone`} isChecked={state === "yes"} isDisabled={isSaving}
                  testID={`${testID}-switch`} onChange={isAllowed => set(id, "microphone", isAllowed)} />
              </SectionRow>
            );
          })}
        </Section>
      )}
      {identity.length > 0 && (
        <Section title={t`Ask you to confirm it’s you`} testID="settings-identity"
          note={t`The computer checks your identity. Apps only learn whether the check passed. Changes take effect the next time you open the app.`}>
          {identity.map(({ id, name, state }) => {
            const testID = `settings-identity-${id}`;
            const isChanging = saving?.id === id && saving.word === "reauthentication";
            const canChoose = state === "yes" || state === "no" || state === "unanswered";
            const value = state === "pending" ? t`Ask on Next Open` : state === "unavailable" ? t`Unavailable` : undefined;
            const label = t`Allow ${name} to ask you to confirm your identity`;
            return (
              <SectionRow key={id} label={name} detail={isChanging ? t`Saving…` : name === id ? undefined : id}
                value={value} isStatus={isChanging} isLabelOfControl={canChoose} testID={testID}>
                {(state === "yes" || state === "no") && (
                  <Switch label={label} isChecked={state === "yes"} isDisabled={isSaving}
                    testID={`${testID}-switch`} onChange={isAllowed => set(id, "reauthentication", isAllowed)} />
                )}
                {state === "unanswered" && (
                  <Select label={label} value="unanswered" isDisabled={isSaving} testID={`${testID}-choice`}
                    options={[
                      { value: "unanswered", label: t`Not Set`, isDisabled: true },
                      { value: "yes", label: t`Allow` },
                      { value: "no", label: t`Don’t Allow` },
                    ]}
                    onChange={choice => {
                      if (choice === "yes" || choice === "no") set(id, "reauthentication", choice === "yes");
                    }} />
                )}
              </SectionRow>
            );
          })}
        </Section>
      )}
      {(isEmpty || (needsRefresh && !isSaving)) && (
        <Section>
          {status === "loading" ? (
            <SectionRow label={t`Checking app permissions…`} isStatus />
          ) : needsRefresh ? (
            <SectionRow label={warning} isStatus testID="settings-permissions-status">
              <Button onPress={refresh} testID="settings-permissions-retry">{t`Check Again`}</Button>
            </SectionRow>
          ) : (
            <SectionRow label={t`No app permissions to show.`} testID="settings-permissions-empty" />
          )}
        </Section>
      )}
    </>
  );
};
