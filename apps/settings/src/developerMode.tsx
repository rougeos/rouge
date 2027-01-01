import type { FC } from "react";
import { Button, Dialog, PasswordInput, Section, SectionRow, Switch } from "@rouge-kit/components";
import { plural, t, Tr } from "@rouge-kit/intl";
import type { DeveloperModeController } from "./useDeveloperMode.ts";
import { useSettingsDialog } from "./useSettingsDialog.ts";

//
// Props.
//

interface DeveloperModeProps extends DeveloperModeController {}

//
// Style.
//

// The row and both confirmations use Kit’s standard controls.

//
// Component.
//

export const DeveloperMode: FC<DeveloperModeProps> = props => {
  const { isOn, isConfirming, isPending, canChange, password, seconds, result,
    onChange, onCancel, onSubmit, onRefresh } = props;

  if (isOn === undefined) {
    return undefined;
  }

  const reason = result?.kind === "refused" ? result.reason : undefined;
  const needsRefresh = result?.kind === "notKnown" || result?.kind === "done";
  const note = isPending ? t`Checking Developer Mode…`
    : result?.kind === "notKnown" ? t`The accounts service couldn’t confirm the change. Check again.`
    : result?.kind === "done" ? t`Waiting for your account to show the change.`
    : !isOn && seconds > 0 ? t`Try again in ${plural(seconds, { one: "# second", other: "# seconds" })}.`
    : reason === "wrong" ? t`The password is incorrect.`
    : reason === "noPassword" || reason === "value" ? t`Check your password and try again.`
    : reason === "early" && result?.kind === "refused" && !result.seconds ? t`Please wait before trying again.`
    : reason === "changed" ? t`Your account changed. Check the setting and try again.`
    : reason === "notAllowed" ? t`You can’t change Developer Mode.`
    : reason === "notYet" ? t`Developer Mode is unavailable.`
    : reason === "noService" ? t`Accounts service unavailable`
    : reason === "notSent" ? t`The change could not be sent.`
    : reason === "busy" ? t`The accounts service is busy. Try again later.`
    : reason === "repair" ? t`Your account needs repair before you can change Developer Mode.`
    : reason && reason !== "early" ? t`Developer Mode could not be changed.`
    : isOn ? t`Open Development in Terminal to work in your Projects folder.`
    : t`Use Terminal to run commands in isolated environments.`;

  useSettingsDialog(isConfirming);
  return (
    <>
      <Section note={note} isStatus testID="settings-development">
        <SectionRow label={t`Developer Mode`} isLabelOfControl>
          <Switch label={t`Developer Mode`} isChecked={isOn} isDisabled={!canChange}
            testID="settings-developer-mode" onChange={onChange} />
        </SectionRow>
        {needsRefresh && (
          <SectionRow label={t`Account Status`}>
            <Button isDisabled={isPending} testID="settings-developer-refresh" onPress={onRefresh}><Tr>Check Again</Tr></Button>
          </SectionRow>
        )}
      </Section>
      {isConfirming && (isOn ? (
        <Dialog title={t`Turn Off Developer Mode?`}
          description={t`Running environments and their Terminal sessions will stop now.\nLinked apps will lose access to your environments.\nYou’ll keep your folders.`}
          confirmLabel={isPending ? t`Turning Off…` : t`Turn Off`} cancelLabel={isPending ? t`Hide` : undefined}
          isConfirmDisabled={!canChange} isDestructive isWide
          testID="settings-developer-stop" onConfirm={onSubmit} onCancel={onCancel} />
      ) : (
        <Dialog title={t`Turn On Developer Mode?`}
          description={t`Only turn this on if you know what your commands do.\nCommands can change or delete your project files.`}
          confirmLabel={isPending ? t`Turning On…` : t`Turn On`} cancelLabel={isPending ? t`Hide` : undefined}
          isConfirmDisabled={!canChange || password.isEmpty}
          testID="settings-developer-enable" onConfirm={onSubmit} onCancel={onCancel}>
          <PasswordInput label={t`Your Password`} password={password} placeholder={t`Your Password`}
            isDisabled={isPending} shouldAutoFocus testID="settings-developer-password" onSubmit={onSubmit} onCancel={onCancel} />
        </Dialog>
      ))}
    </>
  );
};
