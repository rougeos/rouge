// The question before an environment is restarted, rebuilt or removed: what stays and what goes, and
// what is at work and stops (T3016, T3041, T3153, T3155).
import type { FC } from "react";
import { Dialog } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";

//
// Props.
//

interface EnvironmentQuestionProps {
  readonly about: "restart" | "rebuild" | "remove";
  readonly name: string;
  readonly hasFolders: boolean;
  /** What ends with it. */
  readonly ending: string | undefined;
  readonly testID: string;
  readonly onConfirm: () => void;
  readonly onCancel: () => void;
}

//
// Style.
//

// Dialog supplies the layout.

//
// Component.
//

export const EnvironmentQuestion: FC<EnvironmentQuestionProps> = (props) => {
  const { about, name, hasFolders, ending, testID, onConfirm, onCancel } = props;
  const what =
    about === "rebuild"
      ? t.string`${name} keeps its home folder, settings and Homebrew software. Everything else installed in it is deleted.`
      : about === "restart"
        ? t.string`${name} starts again the next time you use it.`
        : hasFolders
          ? t.string`${name} is deleted with its home folder. Your shared folders stay.`
          : t.string`${name} is deleted with its home folder and all files in it.`;
  // Each of whole sentences. A restart first says what stops, then when it starts again.
  const paragraphs = (about === "restart" ? [ending, what] : [what, ending]).filter((one) => one !== undefined);

  return (
    <Dialog
      title={
        about === "restart"
          ? t`Restart Environment?`
          : about === "rebuild"
            ? t`Rebuild Environment?`
            : t`Remove Environment?`
      }
      description={paragraphs.join("\n\n")}
      confirmLabel={about === "restart" ? t`Restart` : about === "rebuild" ? t`Rebuild` : t`Remove`}
      loss="chosen"
      testID={testID}
      onConfirm={onConfirm}
      onCancel={onCancel}
    />
  );
};
