// The last row of an environment's folders while what runs there has the old ones (T3016, T3155).
import { useState, type FC } from "react";
import { Button, SectionRow, Spinner } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { mayConfirm } from "@rouge-kit/react";
import { EnvironmentQuestion } from "./environmentQuestion.tsx";
import type { EnvironmentWork } from "./useEnvironmentWork.ts";

//
// Props.
//

interface EnvironmentRestartProps {
  readonly name: string;
  readonly hasFolders: boolean;
  readonly work: EnvironmentWork | undefined;
  /** What ends with it. */
  readonly ending: string | undefined;
  readonly testID: string;
  readonly onRestart: (() => void) | undefined;
}

//
// Style.
//

// SectionRow supplies the layout.

//
// Component.
//

export const EnvironmentRestart: FC<EnvironmentRestartProps> = (props) => {
  const { name, hasFolders, work, ending, testID, onRestart } = props;
  const [isAsking, setAsking] = useState(false);

  return (
    <>
      <SectionRow
        label={
          work?.kind === "restarting"
            ? t`Restarting…`
            : work?.kind === "restartFailed"
              ? t`Couldn’t restart`
              : t`Restart to apply folder changes`
        }
        isStatus
        testID={testID}
      >
        {work?.kind === "restarting" ? (
          <Spinner size={20} tone="accent" label={t`Restarting ${name}`} isImmediate />
        ) : (
          onRestart && (
            <Button
              label={t`Restart ${name}`}
              isDisabled={work !== undefined && work.kind !== "restartFailed"}
              testID={`${testID}-button`}
              onPress={() => setAsking(true)}
            >
              <Tr>Restart…</Tr>
            </Button>
          )
        )}
      </SectionRow>
      {isAsking && onRestart && (
        <EnvironmentQuestion
          about="restart"
          name={name}
          hasFolders={hasFolders}
          ending={ending}
          testID={`${testID}-question`}
          onConfirm={() => {
            if (mayConfirm()) {
              setAsking(false);
              onRestart();
            }
          }}
          onCancel={() => setAsking(false)}
        />
      )}
    </>
  );
};
