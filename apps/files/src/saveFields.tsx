import type { FC, ReactNode, RefObject } from "react";
import { Column, Row, Select, TextInput, type SelectOption } from "@rouge-kit/components";
import { t, Tr, type Text } from "@rouge-kit/intl";
import type { HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface SaveFieldsProps {
  readonly isSimple: boolean;
  readonly path: string;
  readonly folder: Text;
  readonly places: readonly { readonly path: string; readonly label: Text }[];
  readonly status: Text | undefined;
  readonly name: string;
  readonly nameField: RefObject<HostNode | null>;
  readonly error: Text | undefined;
  readonly isLoading: boolean;
  readonly children?: ReactNode;
  readonly testID: string;
  readonly onFocusName: () => void;
  readonly onChange: (name: string) => void;
  readonly onVisit: (path: string) => void;
  readonly onSave: (name: string) => void;
}

//
// Style.
//

const Panel = tiwi(Column)`
  shrink-0
  gap-fields
  ${{
    layout: {
      simple: `
        mt-controls
        pt-px
        px-dialog
      `,
      card: `
        w-full
        max-w-[440px]
        self-center
        p-dialog
      `,
    },
  }}
`;

const Field = tiwi(Row)`
  items-start
  gap-fields
`;

const Label = tiwi.text`
  w-16
  text-end
  pt-1.5
  text-xs
  text-primary
  shrink-0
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

//
// Component.
//

export const SaveFields: FC<SaveFieldsProps> = props => {
  const {
    isSimple, path, folder, places, status, name, nameField, error, isLoading, children, testID,
    onFocusName, onChange, onVisit, onSave,
  } = props;
  const options: SelectOption[] = [
    { value: "/", label: t`Files` },
    ...places.map(place => ({ value: place.path, label: place.label })),
  ];
  const isCustomFolder = !!path && !places.some(place => place.path === path);
  if (isCustomFolder) {
    options.unshift({ value: "/current", label: folder });
  }

  return (
    <Panel role="none" $layout={isSimple ? "simple" : "card"}>
      <Field role="none">
        <Label><Tr>Save As</Tr></Label>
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
      {children && (
        <Field role="none">
          <Label><Tr>File Type</Tr></Label>
          <Control role="none">{children}</Control>
        </Field>
      )}
      {isSimple && (
        <Field role="none">
          <Label><Tr>Where</Tr></Label>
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
    </Panel>
  );
};
