// T3041. The question before removing an environment: what goes, what stays and what loses it.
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
  const { folders, shells, isRunning, apps, hasOpenApp } = removal;
  const { language } = useLocale();
  const first = folders.length === 1 ? isolated(cleaned(folders[0]!)) : undefined;
  const list = new Intl.ListFormat(languageTag(language)).format(
    folders.map((folder) => isolated(cleaned(folder))),
  );

  return (
    <Dialog
      title={t`Remove Environment?`}
      // Each line is a whole sentence of its own.
      description={[
        t.string`${name} will be removed.`,
        t.string`Software, settings and files saved only inside it will be deleted.`,
        first !== undefined
          ? t.string`Your ${first} folder and everything in it will stay.`
          : t.string`Your folders ${list} and everything in them will stay.`,
        shells > 0 &&
          t.string`${plural(shells, { one: "# shell will end, with what runs in it.", other: "# shells will end, with what runs in them." })}`,
        isRunning && (shells === 0 || hasOpenApp) && t.string`Programs that still run there will stop.`,
        apps === undefined && t.string`Apps linked to it will be unlinked from it.`,
        ...(apps ?? []).map(({ name: app, next }) =>
          next === undefined
            ? t.string`${app} will be unlinked from it.`
            : t.string`${app} will be unlinked from it, and its commands will run in ${next}.`,
        ),
        hasOpenApp && t.string`Open apps can use the folders until they quit.`,
      ]
        .filter(Boolean)
        .join("\n")}
      confirmLabel={t`Remove Environment`}
      isDestructive
      isWide
      testID={`${testID}-confirm`}
      onConfirm={onConfirm}
      onCancel={onCancel}
    />
  );
};
