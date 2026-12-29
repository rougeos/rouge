import type { FC } from "react";
import { Button, Section, SectionRow, Select, Switch } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import type { AnswersService } from "@rouge-kit/system";
import { useIdentityChecks } from "./useIdentityChecks.ts";

//
// Props.
//

interface PermissionsPageProps {
  readonly answersService: Pick<AnswersService, "save">;
}

//
// Style.
//

// The permission uses the same section and controls as the first-launch dialog.

//
// Component.
//

export const PermissionsPage: FC<PermissionsPageProps> = props => {
  const { answersService } = props;
  const { status, rows, saving, problem, set, refresh } = useIdentityChecks(answersService);
  const isSaving = saving !== undefined;
  const needsRefresh = status === "unavailable" || !!problem || rows.some(row => row.state === "unavailable");
  const warning = problem === "changed" ? t`App permissions changed. Check the current setting and try again.`
    : problem === "refused" ? t`Your change couldn’t be saved.`
    : problem === "unknown" ? t`The computer couldn’t confirm your change.`
    : status === "unavailable" ? t`App permissions are unavailable.`
    : t`Some app permissions couldn’t be checked.`;

  return (
    <Section title={t`Ask you to confirm it's you`} testID="settings-identity"
      note={t`The computer checks your identity. Apps only learn whether the check passed. Changes take effect the next time you open the app.`}>
      {status === "loading" && <SectionRow label={t`Checking app permissions…`} isStatus />}
      {status === "ready" && !rows.length && !needsRefresh && (
        <SectionRow label={t`No apps have requested this permission.`} testID="settings-identity-empty" />
      )}
      {status === "ready" && rows.map(({ id, name, state }) => {
        const testID = `settings-identity-${id}`;
        const canChoose = state === "yes" || state === "no" || state === "unanswered";
        const value = state === "pending" ? t`Ask on Next Open` : state === "unavailable" ? t`Unavailable` : undefined;
        const label = t`Allow ${name} to ask you to confirm your identity`;
        return (
          <SectionRow key={id} label={name} detail={name === id ? undefined : id}
            value={value} isLabelOfControl={canChoose} testID={testID}>
            {(state === "yes" || state === "no") && (
              <Switch label={label} isChecked={state === "yes"} isDisabled={isSaving}
                testID={`${testID}-switch`} onChange={isAllowed => set(id, isAllowed)} />
            )}
            {state === "unanswered" && (
              <Select label={label} value="unanswered" isDisabled={isSaving} testID={`${testID}-choice`}
                options={[
                  { value: "unanswered", label: t`Not Set`, isDisabled: true },
                  { value: "yes", label: t`Allow` },
                  { value: "no", label: t`Don’t Allow` },
                ]}
                onChange={choice => {
                  if (choice === "yes" || choice === "no") set(id, choice === "yes");
                }} />
            )}
          </SectionRow>
        );
      })}
      {isSaving && <SectionRow label={t`Saving…`} isStatus testID="settings-identity-saving" />}
      {!isSaving && status !== "loading" && needsRefresh && (
        <SectionRow label={warning} isStatus testID="settings-identity-status">
          <Button onPress={refresh} testID="settings-identity-retry">{t`Check Again`}</Button>
        </SectionRow>
      )}
    </Section>
  );
};
