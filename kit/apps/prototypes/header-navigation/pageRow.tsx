// One row of a page (T545), in the Settings design's look (T372, formRow.tsx): the label at the
// start, what the caller gives at the end (a value, a switch, a button), a hairline above every
// row but the first, at least 40 pt tall. A row that opens a page is pressable as a whole and
// ends with a chevron.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import { Icon, Pressable, Row } from "@rouge-kit/components";
import { chevronRight } from "@rouge-kit/icons";

//
// Props.
//

interface PageRowProps {
  readonly label: string;
  readonly isFirst?: boolean;
  /** Drawn before the label: an app's icon. */
  readonly icon?: ReactNode;
  readonly testID: string;
  /** What stands at the end: a value, a control. */
  readonly children?: ReactNode;
  /** The row opens a page. */
  readonly onOpen?: () => void;
}

//
// Style.
//

const Layout = tiwi(Row)`
  items-center
  gap-3
  w-full
  min-h-10
  py-2

  ${{
    rule: `
      border-t
      border-line-0
    `,
  }}
`;

// Its press fills it to the panel's edges; the hairline stays inset, on the row inside it.
const OpenLayout = tiwi(Pressable)`
  flex
  flex-row
  min-w-0
  -mx-3
  px-3
  active:bg-fill-2
  focus-visible:ring-2
  focus-visible:ring-inset
  ring-focus-ring
`;

const Label = tiwi.text`
  grow
  shrink
  text-xs
  text-primary
  truncate
`;

const End = tiwi(Row)`
  items-center
  gap-1.5
  shrink-0
  max-w-[50%]
`;

const Chevron = tiwi.view`
  shrink-0
  text-secondary
`;

//
// Component.
//

export const PageRow: FC<PageRowProps> = props => {
  const { label, isFirst, icon, testID, children, onOpen } = props;

  return onOpen === undefined ? (
    <Layout role="none" aria-label={label} $rule={!isFirst} testID={testID}>
      {icon}
      <Label>{label}</Label>
      <End role="none">{children}</End>
    </Layout>
  ) : (
    <OpenLayout label={label} testID={testID} onPress={onOpen}>
      <Layout role="none" $rule={!isFirst}>
        {icon}
        <Label>{label}</Label>
        <End role="none">
          {children}
          <Chevron role="none"><Icon icon={chevronRight} size={14} /></Chevron>
        </End>
      </Layout>
    </OpenLayout>
  );
};
