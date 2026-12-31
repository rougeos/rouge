import { useLayoutEffect, useRef, useState, type FC } from "react";
import { CommandScope } from "@rouge-kit/commands";
import { Column, Dialog, TextInput } from "@rouge-kit/components";
import { t, type Text } from "@rouge-kit/intl";
import { native, type HostNode } from "@rouge-kit/react";
import { nameProblem } from "./rename.ts";

//
// Props.
//

interface NameDialogProps {
  readonly folder: Text;
  readonly names: Pick<ReadonlySet<string>, "has">;
  readonly error: Text | undefined;
  readonly isSaving: boolean;
  readonly testID: string;
  readonly onChange: () => void;
  readonly onSave: (name: string) => void;
  readonly onCancel: () => void;
}

//
// Component.
//

export const NameDialog: FC<NameDialogProps> = props => {
  const { folder, names, error, isSaving, testID, onChange, onSave, onCancel } = props;
  const [name, setName] = useState("");
  const [reason, setReason] = useState<Text>();
  const field = useRef<HostNode>(null);
  // A collision can also arrive from the disk after the field was disabled.
  const hasError = !!error;
  useLayoutEffect(() => {
    if (hasError) {
      void native.focusFirst(field);
    }
  }, [hasError]);

  const save = (next: string) => {
    if (isSaving) {
      return;
    }
    // Return can follow a last keystroke before the dialog renders it.
    const problem = next === name && error ? error : nameProblem(names, next);
    if (problem) {
      setReason(problem);
      void native.focusFirst(field);
      return;
    }
    onSave(next);
  };

  return (
    <CommandScope name="name" isModal>
      <Dialog
        title={t`New Folder`}
        description={t`Create a folder in “${folder}”.`}
        confirmLabel={t`Create`}
        isConfirmDisabled={isSaving}
        testID={testID}
        onConfirm={() => save(name)}
        onCancel={isSaving ? undefined : onCancel}
      >
        <Column ref={field} role="none" testID={`${testID}-control`}>
          <TextInput
            key={isSaving ? "saving" : "editing"}
            label={t`Folder name`}
            value={name}
            placeholder={t`Name`}
            error={error ?? reason}
            isDisabled={isSaving}
            spelling="off"
            shouldAutoFocus
            testID={`${testID}-field`}
            onChange={value => {
              setName(value);
              setReason(undefined);
              onChange();
            }}
            onSubmit={save}
          />
        </Column>
      </Dialog>
    </CommandScope>
  );
};
