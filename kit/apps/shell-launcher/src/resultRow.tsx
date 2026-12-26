// A row of what the panel lists: 32 pt in the launcher, 28 in the list of shortcuts, which is there to
// be read. The selected one is in the accent, as in a menu. It never takes the focus, which is the
// field's.
import type { ReactNode, RefObject, FC } from "react";
import { Row } from "@rouge-kit/components";
import type { HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface ResultRowProps {
  readonly label: string;
  readonly size: "regular" | "compact";
  readonly isSelected: boolean;
  readonly isDisabled?: boolean;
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

// What is brought into view with the selected row: the row, and above and under it as much as the
// panel has around its rows, so that a scroll by the keys leaves that room.
const Margin = tiwi.view`
  absolute
  inset-x-0
  -top-1.5
  -bottom-1.5
`;

//
// Component.
//

export const ResultRow: FC<ResultRowProps> = props => {
  const { label, size, isSelected, isDisabled, children, rowRef, testID, onPress } = props;

  return (
    <Layout
      role="option"
      aria-label={label}
      aria-selected={isSelected}
      disabled={isDisabled}
      focusable={false}
      testID={testID}
      $size={size}
      $selected={isSelected}
      onPress={onPress}
    >
      {children}
      {rowRef ? <Margin ref={rowRef} role="none" /> : null}
    </Layout>
  );
};
