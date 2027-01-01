// T3041. The last section of an environment's page: its removal, and what became of it.
import type { FC } from "react";
import { Button, Section, SectionRow, Spinner } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import type { EnvironmentRemoveRequest } from "./useEnvironments.ts";

//
// Props.
//

interface EnvironmentRemoveSectionProps {
  readonly name: string;
  /** Undefined before a press. */
  readonly state: Exclude<EnvironmentRemoveRequest["state"], "removed"> | undefined;
  readonly isDisabled: boolean;
  readonly testID: string;
  readonly onRemove: () => void;
  readonly onCheck: () => void;
}

//
// Style.
//

// Section and SectionRow supply the layout.

//
// Component.
//

export const EnvironmentRemoveSection: FC<EnvironmentRemoveSectionProps> = (props) => {
  const { name, state, isDisabled, testID, onRemove, onCheck } = props;

  return (
    <Section testID={testID}>
      {state === "removing" ? (
        <SectionRow label={t`Removing…`} detail={t`This can take a while.`} isStatus>
          <Spinner size={20} tone="accent" label={t`Removing ${name}`} isImmediate />
        </SectionRow>
      ) : state === "unconfirmed" ? (
        <SectionRow
          label={t`Removal not confirmed`}
          detail={t`The computer didn’t answer. Check whether the environment is still there.`}
          isWarning
          isStatus
        >
          <Button isDisabled={isDisabled} testID={`${testID}-check`} onPress={onCheck}>
            <Tr>Check Again</Tr>
          </Button>
        </SectionRow>
      ) : (
        <SectionRow
          label={state === "failed" ? t`Couldn’t remove the environment` : t`Remove Environment`}
          detail={
            state === "failed"
              ? t`It’s still listed, but what was installed in it may be gone.`
              : undefined
          }
          isWarning={state === "failed"}
          isStatus={state === "failed"}
        >
          <Button
            label={t`Remove ${name}`}
            isDisabled={isDisabled}
            testID={`${testID}-button`}
            onPress={onRemove}
          >
            {state === "failed" ? <Tr>Try Again…</Tr> : <Tr>Remove…</Tr>}
          </Button>
        </SectionRow>
      )}
    </Section>
  );
};
