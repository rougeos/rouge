// The end of an environment's page: Rebuild, which makes its system new and keeps its home, and
// Remove, which takes the home too (T3041, T3153, T3155). Each asks first, and the row of each says
// how it goes.
import { useState, type FC } from "react";
import { Button, Section, SectionRow, Spinner } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { mayConfirm } from "@rouge-kit/react";
import { EnvironmentQuestion } from "./environmentQuestion.tsx";
import { downloadedSize } from "./environmentWords.ts";
import type { EnvironmentWork } from "./useEnvironmentWork.ts";

//
// Props.
//

interface EnvironmentEndProps {
  readonly name: string;
  readonly hasFolders: boolean;
  readonly work: EnvironmentWork | undefined;
  /** What ends with either. */
  readonly ending: string | undefined;
  readonly testID: string;
  /** Undefined where it cannot be rebuilt: its row is then left out. */
  readonly onRebuild: (() => void) | undefined;
  readonly onCancelRebuild: (() => void) | undefined;
  readonly onRemove: () => void;
}

//
// Style.
//

// Section, SectionRow and Dialog supply the layout.

//
// Component.
//

export const EnvironmentEnd: FC<EnvironmentEndProps> = (props) => {
  const { name, hasFolders, work, ending, testID, onRebuild, onCancelRebuild, onRemove } = props;
  const [question, ask] = useState<"rebuild" | "remove">();
  const isAtWork =
    work?.kind === "restarting" || work?.kind === "rebuilding" || work?.kind === "removing";

  return (
    <>
      <Section testID={`${testID}-end`}>
        {onRebuild &&
          (work?.kind === "rebuilding" ? (
            <SectionRow
              label={work.isWaitingForNetwork ? t`Waiting for the network…` : t`Rebuilding…`}
              value={downloadedSize(work.received, work.total)}
              isAlignedNumber
              isStatus
              testID={`${testID}-rebuild`}
            >
              <Spinner
                size={20}
                tone="accent"
                label={t`Rebuilding ${name}`}
                isImmediate
                isStill={work.isWaitingForNetwork}
                value={
                  work.received !== undefined && work.total
                    ? Math.min(1, work.received / work.total)
                    : undefined
                }
              />
              {/* No question: nothing is lost by it. */}
              {work.phase !== "replacing" && onCancelRebuild && (
                <Button
                  label={t`Cancel rebuilding ${name}`}
                  testID={`${testID}-rebuild-cancel`}
                  onPress={onCancelRebuild}
                >
                  <Tr>Cancel</Tr>
                </Button>
              )}
            </SectionRow>
          ) : work?.kind === "rebuildFailed" ? (
            <SectionRow
              label={t`Couldn’t rebuild`}
              detail={
                work.reason === "noNetwork"
                  ? t`There’s no internet connection. The environment wasn’t changed.`
                  : work.reason === "diskFull"
                    ? t`There isn’t enough space. The environment wasn’t changed.`
                    : t`The environment wasn’t changed.`
              }
              isStatus
              testID={`${testID}-rebuild`}
            >
              {/* What was opened since the first question ends with it too. */}
              <Button
                testID={`${testID}-rebuild-button`}
                onPress={() => (ending === undefined ? onRebuild() : ask("rebuild"))}
              >
                <Tr>Try Again</Tr>
              </Button>
            </SectionRow>
          ) : (
            <SectionRow
              label={t`Rebuild`}
              detail={t`Makes the system new. The home folder and Homebrew stay.`}
              testID={`${testID}-rebuild`}
            >
              <Button
                label={t`Rebuild ${name}`}
                isDisabled={isAtWork}
                testID={`${testID}-rebuild-button`}
                onPress={() => ask("rebuild")}
              >
                <Tr>Rebuild…</Tr>
              </Button>
            </SectionRow>
          ))}
        {work?.kind === "removing" ? (
          <SectionRow label={t`Removing…`} isStatus testID={`${testID}-remove`}>
            <Spinner size={20} tone="accent" label={t`Removing ${name}`} isImmediate />
          </SectionRow>
        ) : (
          <SectionRow
            label={work?.kind === "removeFailed" ? t`Couldn’t remove` : t`Remove`}
            isStatus={work?.kind === "removeFailed"}
            testID={`${testID}-remove`}
          >
            <Button
              variant="danger"
              label={t`Remove ${name}`}
              isDisabled={isAtWork}
              testID={`${testID}-remove-button`}
              onPress={() => ask("remove")}
            >
              <Tr>Remove…</Tr>
            </Button>
          </SectionRow>
        )}
      </Section>
      {question && !isAtWork && (
        <EnvironmentQuestion
          about={question}
          name={name}
          hasFolders={hasFolders}
          ending={ending}
          testID={`${testID}-question`}
          onConfirm={() => {
            if (mayConfirm()) {
              ask(undefined);
              (question === "rebuild" ? onRebuild : onRemove)?.();
            }
          }}
          onCancel={() => ask(undefined)}
        />
      )}
    </>
  );
};
