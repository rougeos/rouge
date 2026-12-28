import type { FC, RefObject } from "react";
import { Button, Column, Row, Select, TextInput, type SelectOption } from "@rouge-kit/components";
import { t, Tr, type Text } from "@rouge-kit/intl";
import type { HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface SaveActionsProps {
  readonly isSimple: boolean;
  readonly path: string;
  readonly folder: Text;
  readonly places: readonly { readonly path: string; readonly label: Text }[];
  readonly status: Text | undefined;
  readonly name: string;
  readonly nameField: RefObject<HostNode | null>;
  readonly error: Text | undefined;
  readonly isLoading: boolean;
  readonly isQuickLookOpen: boolean;
  readonly canSave: boolean;
  readonly action: Text;
  readonly testID: string;
  readonly onFocusName: () => void;
  readonly onChange: (name: string) => void;
  readonly onVisit: (path: string) => void;
  readonly onToggle: () => void;
  readonly onSave: (name: string) => void;
  readonly onCancel: () => void;
}

//
// Style.
//

const Panel = tiwi(Column)`
  shrink-0
  ${{
    layout: {
      simple: `
        px-5
        pt-[5px]
        pb-4
        gap-4
      `,
      full: `
        flex-row
        items-start
        gap-3
        pe-3
        pt-1
        pb-3
      `,
    },
  }}
`;

const Field = tiwi(Row)`
  min-w-0
  items-start
  ${{
    layout: {
      simple: "gap-3",
      full: `
        flex-1
        gap-2
      `,
    },
  }}
`;

const Label = tiwi.text`
  pt-1.5
  text-xs
  text-primary
  shrink-0
  ${{
    simple: `
      w-16
      text-end
    `,
  }}
`;

const Control = tiwi(Column)`
  min-w-0
  flex-1
`;

const Notice = tiwi.text`
  mt-1.5
  text-xs
  text-danger
  whitespace-normal
`;

const Actions = tiwi(Row)`
  items-center
  gap-2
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
  const {
    isSimple, path, folder, places, status, name, nameField, error, isLoading, isQuickLookOpen, canSave, action, testID,
    onFocusName, onChange, onVisit, onToggle, onSave, onCancel,
  } = props;
  const options: SelectOption[] = [
    { value: "/", label: t`Home` },
    ...places.map(place => ({ value: place.path, label: place.label })),
  ];
  const isCustomFolder = !!path && !places.some(place => place.path === path);
  if (isCustomFolder) {
    options.unshift({ value: "/current", label: folder });
  }

  const layout = isSimple ? "simple" : "full";
  return (
    <Panel role="none" $layout={layout}>
      <Field role="none" $layout={layout}>
        <Label $simple={isSimple}><Tr>Save As</Tr></Label>
        <Control ref={nameField} role="none" testID={`${testID}-name-control`} onFocusWithin={hasFocus => { if (hasFocus) { onFocusName(); } }}>
          <TextInput
            key={isLoading ? "waiting" : "ready"}
            label={t`Save As`}
            value={name}
            size="large"
            error={error}
            spelling="off"
            shouldAutoFocus={isSimple}
            isDisabled={isLoading}
            testID={`${testID}-name`}
            onChange={onChange}
            onSubmit={onSave}
          />
          {status && <Notice role="alert">{status}</Notice>}
        </Control>
      </Field>
      {isSimple && (
        <Field role="none" $layout="simple">
          <Label $simple><Tr>Where</Tr></Label>
          <Control role="none">
            <Select
              label={t`Where`}
              isDisabled={isLoading}
              size="large"
              options={options}
              value={isCustomFolder ? "/current" : path || "/"}
              onChange={target => { if (target !== "/current") { onVisit(target === "/" ? "" : target); } }}
              testID={`${testID}-location`}
            />
          </Control>
        </Field>
      )}
      <Actions role="none">
        {isSimple && <Button size="large" testID={`${testID}-browse`} onPress={onToggle}><Tr>Browse…</Tr></Button>}
        {isSimple && <Space role="none" />}
        <Button size="large" isCancel={!isQuickLookOpen} onPress={onCancel} testID={`${testID}-cancel`}><Tr>Cancel</Tr></Button>
        <Confirm role="none">
          <Button size="large" variant="primary" isDefault isDisabled={!canSave} onPress={() => onSave(name)} testID={`${testID}-save`}>
            {action}
          </Button>
        </Confirm>
      </Actions>
    </Panel>
  );
};
