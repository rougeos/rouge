// T3016. The question before stopping an environment. It names what it can, and claims no more.
import type { FC } from "react";
import { Dialog } from "@rouge-kit/components";
import { plural, t } from "@rouge-kit/intl";
import type { Ending } from "./environmentStop.ts";

//
// Props.
//

interface EnvironmentStopDialogProps {
  readonly name: string;
  readonly ending: Ending;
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

export const EnvironmentStopDialog: FC<EnvironmentStopDialogProps> = (props) => {
  const { name, ending, testID, onConfirm, onCancel } = props;
  const { shells, apps } = ending;
  const count = apps?.length;
  const app = apps?.[0];
  const canName = shells > 0 || !!count;

  return (
    <Dialog
      title={t`Stop Environment?`}
      // Each line is a whole sentence of its own.
      description={[
        t.string`${name} will stop.`,
        shells > 0 &&
          t.string`${plural(shells, { one: "# shell will end, with what runs in it.", other: "# shells will end, with what runs in them." })}`,
        !canName && t.string`Programs that still run there will stop.`,
        canName && apps === undefined && t.string`Commands that linked apps run there will stop.`,
        count === 1 && t.string`Commands that ${app} runs there will stop.`,
        count !== undefined &&
          count > 1 &&
          t.string`${plural(count, { one: "Commands that # app runs there will stop.", other: "Commands that # apps run there will stop." })}`,
        t.string`Your files and installed software are kept.`,
      ]
        .filter(Boolean)
        .join("\n")}
      confirmLabel={t`Stop Environment`}
      isDestructive
      testID={`${testID}-confirm`}
      onConfirm={onConfirm}
      onCancel={onCancel}
    />
  );
};
