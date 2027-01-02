// The question before an environment is rebuilt or removed: what stays and what goes, then what is at
// work and stops (T3041, T3153, T3155).
import type { FC } from "react";
import { Dialog } from "@rouge-kit/components";
import { formatSize, t } from "@rouge-kit/intl";

//
// Props.
//

interface EnvironmentQuestionProps {
  readonly about: "rebuild" | "remove";
  readonly name: string;
  readonly hasFolders: boolean;
  /** The size of its home in bytes, once it is known. */
  readonly homeSize: number | undefined;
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
  const { about, name, hasFolders, homeSize, ending, testID, onConfirm, onCancel } = props;
  const home = homeSize === undefined ? undefined : formatSize(homeSize);
  const what =
    about === "rebuild"
      ? t.string`${name} keeps its home folder, settings and Homebrew software. Everything else installed in it is deleted.`
      : home === undefined
        ? hasFolders
          ? t.string`${name} is deleted with its home folder. Your shared folders stay.`
          : t.string`${name} is deleted with its home folder and all files in it.`
        : hasFolders
          ? t.string`${name} is deleted with its home folder (${home}). Your shared folders stay.`
          : t.string`${name} is deleted with its home folder (${home}) and all files in it.`;

  return (
    <Dialog
      title={about === "rebuild" ? t`Rebuild Environment?` : t`Remove Environment?`}
      // Two paragraphs, each of whole sentences.
      description={ending === undefined ? what : `${what}\n\n${ending}`}
      confirmLabel={about === "rebuild" ? t`Rebuild` : t`Remove`}
      loss="chosen"
      testID={testID}
      onConfirm={onConfirm}
      onCancel={onCancel}
    />
  );
};
