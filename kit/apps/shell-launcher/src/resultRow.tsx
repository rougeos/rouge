// A row of what the panel lists: 32 pt in the launcher, 28 in the list of shortcuts, which is there to
// be read. The selected one is in the accent, as in a menu. It never takes the focus, which is the
// field's.
import type { ReactNode, RefObject, FC } from "react";
import { Row } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import type { HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface ResultRowProps {
  readonly label: Text;
  /** What a screen reader says after the label. */
  readonly description?: Text;
  readonly size: "regular" | "compact";
  readonly isSelected: boolean;
  readonly isDisabled?: boolean;
  /** Undefined for one that has no check. */
  readonly isChecked?: boolean;
  readonly children: ReactNode;
  readonly rowRef?: RefObject<HostNode | null>;
  readonly testID: string;
  readonly onPress: () => void;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  shrink-0
  gap-2.5
  px-2.5
  rounded-md
  corner-continuous
  text-primary

  ${{
    size: {
      regular: "h-8",
      compact: "h-7",
    },
    selected: `
      bg-accent
      text-accent-ink
    `,
  }}
`;

//
// Component.
//

export const ResultRow: FC<ResultRowProps> = props => {
  const { label, description, size, isSelected, isDisabled, isChecked, children, rowRef, testID, onPress } = props;

  return (
    <Layout
      ref={rowRef}
      role="option"
      aria-label={label}
      aria-description={description}
      aria-selected={isSelected}
      aria-checked={isChecked}
      disabled={isDisabled}
      focusable={false}
      testID={testID}
      $size={size}
      $selected={isSelected}
      onPress={onPress}
    >
      {children}
    </Layout>
  );
};
