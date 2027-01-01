// T3016. The row over an environment's folders while what runs there has the old ones, and what
// became of stopping it. The service can only stop an environment; the next use starts it.
import type { FC } from "react";
import { Button, SectionRow, Spinner } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import type { EnvironmentStopRequest } from "./useEnvironments.ts";

//
// Props.
//

interface EnvironmentStopRowProps {
  readonly name: string;
  /** Undefined before a press. */
  readonly state: EnvironmentStopRequest["state"] | undefined;
  /** A press asks first. */
  readonly isAsked: boolean;
  readonly isDisabled: boolean;
  readonly testID: string;
  readonly onStop: () => void;
}

//
// Style.
//

// SectionRow supplies the layout.

//
// Component.
//

export const EnvironmentStopRow: FC<EnvironmentStopRowProps> = (props) => {
  const { name, state, isAsked, isDisabled, testID, onStop } = props;

  if (state === "stopping") {
    return (
      <SectionRow label={t`Stopping…`} detail={t`This can take a few seconds.`} isStatus testID={testID}>
        <Spinner size={20} tone="accent" label={t`Stopping ${name}`} isImmediate />
      </SectionRow>
    );
  }
  if (state === "stopped") {
    return (
      <SectionRow
        label={t`Environment stopped`}
        detail={t`Your folder changes apply when you next use it.`}
        isStatus
        testID={testID}
      />
    );
  }
  return (
    <SectionRow
      label={state === "failed" ? t`Couldn’t stop the environment` : t`Folder changes not applied`}
      detail={
        state === "failed"
          ? t`It still has its old folders.`
          : t`Stop the environment to apply them. It starts again when you next use it.`
      }
      isWarning={state === "failed"}
      isStatus
      testID={testID}
    >
      <Button
        label={t`Stop ${name}`}
        isDisabled={isDisabled}
        testID={`${testID}-button`}
        onPress={onStop}
      >
        {state === "failed" ? (
          isAsked ? (
            <Tr>Try Again…</Tr>
          ) : (
            <Tr>Try Again</Tr>
          )
        ) : isAsked ? (
          <Tr>Stop…</Tr>
        ) : (
          <Tr>Stop</Tr>
        )}
      </Button>
    </SectionRow>
  );
};
