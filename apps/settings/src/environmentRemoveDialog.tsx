// T3041. The question before removing an environment: what goes and stays, and what is in use.
import type { FC } from "react";
import { Dialog } from "@rouge-kit/components";
import { languageTag, plural, t, useLocale } from "@rouge-kit/intl";
import { cleaned, isolated } from "@rouge-kit/system";
import type { Removal } from "./environmentRemoval.ts";

//
// Props.
//

interface EnvironmentRemoveDialogProps {
  readonly name: string;
  readonly removal: Removal;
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

export const EnvironmentRemoveDialog: FC<EnvironmentRemoveDialogProps> = (props) => {
  const { name, removal, testID, onConfirm, onCancel } = props;
  const { folders, shells, isRunning, apps } = removal;
  const { language } = useLocale();
  const listOf = (words: readonly string[]) =>
    new Intl.ListFormat(languageTag(language)).format(words.map((word) => isolated(cleaned(word))));
  const first = folders.length === 1 ? isolated(cleaned(folders[0]!)) : undefined;
  const list = listOf(folders);
  const unlinked = apps?.length ? listOf(apps) : undefined;
  const kept =
    first !== undefined
      ? t.string`Your ${first} folder will stay.`
      : folders.length > 3
        ? t.string`Your folders will stay.`
        : t.string`Your folders ${list} will stay.`;
  const lost = [
    shells > 0 &&
      t.string`${plural(shells, { one: "# shell will end.", other: "# shells will end." })}`,
    isRunning && shells === 0 && t.string`What runs in it will stop.`,
    apps === undefined && t.string`Apps linked to it will be unlinked.`,
    unlinked !== undefined && t.string`${unlinked} will be unlinked.`,
  ]
    .filter(Boolean)
    .join(" ");

  return (
    <Dialog
      title={t`Remove Environment?`}
      // Two paragraphs of whole sentences: what goes and stays, then what is in use.
      description={[
        `${t.string`Software and files saved only inside ${name} will be deleted.`} ${kept}`,
        lost,
      ]
        .filter(Boolean)
        .join("\n\n")}
      confirmLabel={t`Remove`}
      isDestructive
      isWide
      testID={`${testID}-confirm`}
      onConfirm={onConfirm}
      onCancel={onCancel}
    />
  );
};
