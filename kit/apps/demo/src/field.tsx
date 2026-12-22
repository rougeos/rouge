// A one-line text field.
import type { FC } from "react";
import type { Text } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface FieldProps {
  readonly value: string;
  readonly placeholder?: string;
  readonly label?: Text;
  readonly className?: string;
  readonly testID?: string;
  readonly onChangeText: (v: string) => void;
  readonly onSubmit?: (v: string) => void;
}

//
// Style.
//

const FieldBox = tiwi.input`
  h-9
  px-3
  rounded-lg
  bg-canvas
  border
  border-line
  text-sm
  text-ink
  focus:border-accent
`;

//
// Component.
//

export const Field: FC<FieldProps> = props => {
  const { value, placeholder, label, className, testID, onChangeText, onSubmit } = props;
  return (
    <FieldBox
      testID={testID}
      aria-label={label ?? placeholder}
      value={value}
      onChangeText={onChangeText}
      onSubmit={onSubmit}
      placeholder={placeholder}
      className={className}
    />
  );
};
