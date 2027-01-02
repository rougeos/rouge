import type { FC, ReactNode } from "react";
import { Button, Section, SectionRow } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";

//
// Props.
//

interface AccountPageProps {
  readonly isAdministrator: boolean | undefined;
  readonly isChecking: boolean;
  readonly children: ReactNode;
  readonly onRetry: () => void;
  readonly onChangePassword: () => void;
}

//
// Style.
//

// Account uses the same sections as the other Settings pages.

//
// Component.
//

export const AccountPage: FC<AccountPageProps> = props => {
  const { isAdministrator, isChecking, children, onRetry, onChangePassword } = props;

  return (
    <>
      <Section>
        {isAdministrator === undefined ? (
          <SectionRow label={t`Account Type`} testID="settings-account-type">
            <Button isDisabled={isChecking} testID="settings-account-retry" onPress={onRetry}><Tr>Check Again</Tr></Button>
          </SectionRow>
        ) : (
          <SectionRow label={t`Account Type`} value={isAdministrator ? t`Administrator` : t`Standard`} testID="settings-account-type" />
        )}
      </Section>
      <Section>
        <SectionRow label={t`Password`} testID="settings-account-password">
          <Button label={t`Change Password`} testID="settings-password-open" onPress={onChangePassword}><Tr>Change…</Tr></Button>
        </SectionRow>
      </Section>
      {children}
    </>
  );
};
