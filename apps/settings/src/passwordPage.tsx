import { useLayoutEffect, type FC } from "react";
import { Button, Column, PasswordInput, Row, Section, SectionRow } from "@rouge-kit/components";
import { plural, t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import type { ChangePasswordController } from "./useChangePassword.ts";

//
// Props.
//

interface PasswordPageProps extends ChangePasswordController {}

//
// Style.
//

const Form = tiwi(Column)`
  w-full
  gap-fields
`;

const Field = tiwi(Column)`
  w-1/2
`;

const Actions = tiwi(Row)`
  justify-end
  gap-controls
`;

const Notice = tiwi.text`
  px-3
  text-xs
  text-secondary
  whitespace-normal
`;

//
// Component.
//

export const PasswordPage: FC<PasswordPageProps> = props => {
  const { status, isKnownToAdministrator, password, newPassword, repeat, isPending, canChange, seconds,
    result, invalid, onSubmit, onCancel } = props;

  // Focus after the fields have been enabled again following a refusal.
  useLayoutEffect(() => {
    if (invalid) {
      const fields = { password, newPassword, repeat };
      fields[invalid.field].focus();
    }
  }, [invalid, password, newPassword, repeat]);

  if (status !== "ready") {
    return (
      <Section testID="settings-password">
        <SectionRow label={status === "noService" ? t`Accounts service unavailable`
          : status === "unknown" ? t`Account information unavailable` : t`You can’t change your password.`}
          testID="settings-password-status" />
      </Section>
    );
  }

  const currentError = invalid?.field !== "password" || !password.isEmpty ? undefined
    : invalid.reason === "wrong" ? t`The current password is incorrect.`
    : invalid.reason === "value" ? t`Check your current password.` : t`Enter your current password.`;
  const newError = invalid?.field !== "newPassword" || !newPassword.isEmpty ? undefined
    : invalid.reason === "value" ? t`Choose a different password.` : t`Enter a new password.`;
  const repeatError = invalid?.field !== "repeat" || !repeat.isEmpty ? undefined
    : invalid.reason === "notSame" ? t`The new passwords don’t match.` : t`Repeat your new password.`;
  const reason = result?.kind === "refused" ? result.reason : undefined;
  const isEmpty = password.isEmpty && newPassword.isEmpty && repeat.isEmpty;
  const note = isPending ? t`Changing your password…`
    : seconds > 0 ? t`Try again in ${plural(seconds, { one: "# second", other: "# seconds" })}.`
    : result?.kind === "done" && isEmpty ? t`Your password has been changed.`
    : result?.kind === "notKnown" ? t`The accounts service could not confirm whether your password changed.`
    : reason === "changed" ? t`Your account changed. Enter your passwords again.`
    : reason === "notAllowed" ? t`You can’t change your password.`
    : reason === "notYet" ? t`Password changes are unavailable.`
    : reason === "noService" ? t`Accounts service unavailable`
    : reason === "notSent" ? t`The change could not be sent.`
    : reason === "early" && result?.kind === "refused" && !result.seconds ? t`Please wait before trying again.`
    : reason === "noPassword" ? t`Check all three fields and try again.`
    : reason === "busy" ? t`The accounts service is busy. Try again later.`
    : reason === "memory" ? t`There isn’t enough memory to change your password. Try again later.`
    : reason === "repair" ? t`Your account needs repair before you can change your password.`
    : reason && !invalid && reason !== "early" ? t`Your password could not be changed.`
    : undefined;

  return (
    <Form role="none">
      <Section title={t`Change My Password`} testID="settings-password">
        {isKnownToAdministrator && (
          <SectionRow label={t`An administrator knows your password. Choose one of your own.`} testID="settings-password-shared" />
        )}
        <SectionRow label={t`Current Password`} isLabelOfControl>
          <Field role="none">
            <PasswordInput label={t`Current Password`} password={password} error={currentError} isDisabled={isPending}
              testID="settings-password-current" onSubmit={onSubmit} onCancel={onCancel} />
          </Field>
        </SectionRow>
        <SectionRow label={t`New Password`} isLabelOfControl>
          <Field role="none">
            <PasswordInput label={t`New Password`} password={newPassword} error={newError} isDisabled={isPending}
              testID="settings-password-new" onSubmit={onSubmit} onCancel={onCancel} />
          </Field>
        </SectionRow>
        <SectionRow label={t`Repeat New Password`} isLabelOfControl>
          <Field role="none">
            <PasswordInput label={t`Repeat New Password`} password={repeat} error={repeatError} isDisabled={isPending}
              testID="settings-password-repeat" onSubmit={onSubmit} onCancel={onCancel} />
          </Field>
        </SectionRow>
      </Section>
      <Actions role="none">
        <Button isDisabled={isPending || isEmpty} testID="settings-password-clear" onPress={onCancel}><Tr>Clear</Tr></Button>
        <Button variant="primary" isDisabled={!canChange} testID="settings-password-submit" onPress={onSubmit}>
          <Tr>Change Password</Tr>
        </Button>
      </Actions>
      {note && <Notice role="status" testID="settings-password-note">{note}</Notice>}
    </Form>
  );
};
