import type { FC } from "react";
import { Button, Row } from "@rouge-kit/components";
import { Tr, type Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface SaveActionsProps {
  readonly isSimple: boolean;
  readonly isQuickLookOpen: boolean;
  readonly canSave: boolean;
  readonly action: Text;
  readonly testID: string;
  readonly onToggle: () => void;
  readonly onSave: () => void;
  readonly onCancel: () => void;
}

//
// Style.
//

const Actions = tiwi(Row)`
  items-center
  justify-end
  shrink-0
  gap-controls
  ${{
    layout: {
      simple: "p-dialog",
      full: `
        pe-panel
        pt-1
        pb-panel
      `,
    },
  }}
`;

const Confirm = tiwi.view`
  max-w-[160px]
`;

const Space = tiwi.view`
  flex-1
`;

//
// Component.
//

export const SaveActions: FC<SaveActionsProps> = props => {
  const { isSimple, isQuickLookOpen, canSave, action, testID, onToggle, onSave, onCancel } = props;
  return (
    <Actions role="none" $layout={isSimple ? "simple" : "full"}>
      {isSimple && <Button size="large" testID={`${testID}-browse`} onPress={onToggle}><Tr>Browse…</Tr></Button>}
      {isSimple && <Space role="none" />}
      <Button size="large" isCancel={!isQuickLookOpen} onPress={onCancel} testID={`${testID}-cancel`}><Tr>Cancel</Tr></Button>
      <Confirm role="none">
        <Button size="large" variant="primary" isDefault isDisabled={!canSave} onPress={onSave} testID={`${testID}-save`}>
          {action}
        </Button>
      </Confirm>
    </Actions>
  );
};
