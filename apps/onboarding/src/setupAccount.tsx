import { useRef, useState, type FC, type RefObject } from "react";
import { Section, SectionRow, TextInput } from "@rouge-kit/components";
import { circleUserRound } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { checkComputerName, type computer } from "@rouge-kit/system";
import type { FirstAccount, FirstAccountPrivacy } from "@rouge-kit/system/first-account";
import type { ComputerAnswers } from "./computerAnswers.ts";
import { SetupPanel } from "./setupPanel.tsx";
import { useSetupAccount } from "./useSetupAccount.ts";

//
// Props.
//

export interface AccountNames {
  readonly full: string;
  readonly login?: string;
  readonly computer?: string;
}

interface SetupAccountProps {
  readonly settings: typeof computer | undefined;
  readonly account: Extract<FirstAccount, { kind: "ready" | "making" }>;
  readonly answers: ComputerAnswers | undefined;
  readonly zone: string | undefined;
  readonly privacy: FirstAccountPrivacy | undefined;
  readonly names: AccountNames;
  readonly isLarge: boolean;
  readonly isStrong: boolean;
  readonly onChange: (names: AccountNames) => void;
  readonly onBack: () => void;
}

//
// Style.
//

const Notice = tiwi.text`
  text-sm
  text-primary
  text-center
  whitespace-normal
`;

//
// Component.
//

export const SetupAccount: FC<SetupAccountProps> = props => {
  const { settings, account, answers, zone, privacy, names, isLarge, isStrong, onChange, onBack } = props;
  const { offered, isSaving, hasFailed, create } = useSetupAccount(settings, account);
  const name = names.full.trim();
  const first = name.split(/\s/, 1)[0].normalize("NFKD").toLowerCase().replace(/[^a-z0-9]/g, "");
  const login = names.login ?? (name ? first || "user" : "");
  const computerName = names.computer ?? offered ?? "";
  const { isUsable } = checkComputerName(computerName);
  // D248's first-account exception. Never put either value in props or in the draft.
  const password = useRef("");
  const repeated = useRef("");
  const [match, setMatch] = useState<"empty" | "typing" | "different" | "same">("empty");
  const type = (field: RefObject<string>, text: string) => {
    field.current = text;
    // Wait for full length, Return or leaving the field before reporting a short confirmation.
    setMatch(!repeated.current ? "empty" : repeated.current.length < password.current.length ? "typing"
      : password.current === repeated.current ? "same" : "different");
  };
  const checkConfirmation = match === "typing" ? () => setMatch("different") : undefined;
  const isMaking = account.kind === "making";
  const isDisabled = isSaving || isMaking;
  const before = account.kind === "ready" ? account.before : undefined;
  const reason = before?.kind === "refused" ? before.reason : undefined;
  const canSubmit = !isDisabled && name && login.trim() && isUsable && match === "same" && answers && privacy && zone;
  const submit = () => {
    if (answers && privacy && zone && password.current && password.current === repeated.current) {
      create(computerName, zone, { name, user: login.trim(), language: answers.language,
        layout: answers.keyboard.layout, variant: answers.keyboard.variant, privacy },
        () => password.current === repeated.current ? password.current : "");
    }
  };

  return (
    <SetupPanel page="account" icon={circleUserRound} title={t`Your first account`}
      description={t`You’ll be the administrator of this computer.`} isLarge={isLarge} isStrong={isStrong}
      action={isMaking ? t`Creating Account…` : isSaving ? t`Saving…` : undefined}
      isBusy={isSaving} onBack={isMaking ? account.leave : onBack} onContinue={canSubmit ? submit : undefined}>
      {before?.kind === "undone" && (
        <Notice role="alert" testID="setup-void"><Tr>The previous recovery key no longer works. Enter your password again.</Tr></Notice>
      )}
      <Section>
        <SectionRow label={t`Full name`} isLabelOfControl>
          <TextInput label={t`Full name`} variant="row" placeholder={t`Enter your name`} spelling="off" shouldAutoFocus
            isDisabled={isDisabled} value={names.full} testID="setup-full-name" onChange={full => onChange({ ...names, full })} />
        </SectionRow>
        <SectionRow label={t`Account name`} isLabelOfControl>
          <TextInput label={t`Account name`} variant="row" placeholder={t`Choose a username`} spelling="off"
            isDisabled={isDisabled} value={login} testID="setup-account-name" onChange={login => onChange({ ...names, login })} />
        </SectionRow>
        <SectionRow label={t`Password`} isLabelOfControl>
          <TextInput label={t`Password`} variant="row" isSecure isDisabled={isDisabled}
            testID="setup-password" onChange={text => type(password, text)} />
        </SectionRow>
        <SectionRow label={t`Confirm password`} isLabelOfControl>
          <TextInput label={t`Confirm password`} variant="row" isSecure isDisabled={isDisabled}
            testID="setup-repeat" onChange={text => type(repeated, text)}
            onSubmit={checkConfirmation} onLeave={checkConfirmation} />
        </SectionRow>
        <SectionRow label={t`Computer name`} isLabelOfControl>
          <TextInput label={t`Computer name`} variant="row" placeholder={t`Name this computer`} spelling="off"
            isDisabled={isDisabled} value={computerName} testID="setup-computer-name"
            onChange={computer => onChange({ ...names, computer })} />
        </SectionRow>
      </Section>
      {match === "different" ? <Notice role="alert"><Tr>The passwords don’t match.</Tr></Notice>
        : computerName && !isUsable ? <Notice role="alert"><Tr>Use letters A–Z, numbers and hyphens for the computer name.</Tr></Notice>
        : hasFailed ? <Notice role="alert" testID="setup-name-error"><Tr>Couldn’t confirm the computer name. Check your choices and try again.</Tr></Notice>
        : reason && (
          <Notice role="alert" testID="setup-account-error">
            {reason === "user" ? <Tr>Choose another account name. Start with a lowercase letter and use lowercase letters, numbers, underscores or hyphens.</Tr>
              : reason === "name" ? <Tr>Check your full name and try again.</Tr>
              : reason === "password" ? <Tr>Choose another password.</Tr>
              : reason === "space" ? <Tr>There isn’t enough disk space to create the account.</Tr>
              : reason === "memory" ? <Tr>There isn’t enough memory to create the account.</Tr>
              : reason === "busy" ? <Tr>The computer is busy. Try again in a moment.</Tr>
              : <Tr>Couldn’t create the account. Check your choices and try again.</Tr>}
          </Notice>
        )}
    </SetupPanel>
  );
};
