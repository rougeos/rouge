// What a pane shows when it has nothing in it (T951): a title, one sentence, and where they help an
// icon and one action. The quiet look, which the owner chose, in two spacings: the first round's and
// a roomier one. The one chosen becomes the library's control, and the prop `spacing` goes.
import type { FC, ReactNode } from "react";
import { Column, Icon } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import type { Icon as IconData } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { PaneLoading } from "./paneLoading.tsx";

//
// Types.
//

export type EmptyStateSpacing = "first" | "roomier";

//
// Constants.
//

const ICON_SIZE = 32;
const ICON_STROKE = 1.25;

//
// Props.
//

interface EmptyStateProps {
  readonly spacing: EmptyStateSpacing;
  readonly title: Text;
  /** One sentence: what will be here, or how to get something here. */
  readonly description: Text;
  /** Where the sentence wraps, so that its lines come out about equally long. Worked out by hand for
   *  this prototype: the toolkit cannot balance lines yet. Undefined: lines as full as they can be. */
  readonly balancedWidth: number | undefined;
  readonly icon?: IconData;
  /** It is not known yet whether there is anything: a busy sign after a moment, never the texts. */
  readonly isLoading?: boolean;
  readonly testID: string;
  /** The one action, a Button. */
  readonly children?: ReactNode;
}

//
// Style.
//

const Layout = tiwi(Column)`
  items-center
  justify-center
  w-full
  h-full

  ${{
    spacing: {
      first: `
        px-5
        py-6
      `,
      roomier: `
        px-6
        py-8
      `,
    },
  }}
`;

const Glyph = tiwi.view`
  shrink-0
  text-tertiary

  ${{
    spacing: {
      first: `mb-2`,
      roomier: `mb-3`,
    },
  }}
`;

const Title = tiwi.text`
  max-w-[300px]
  text-sm
  font-semibold
  text-secondary
  text-center
  whitespace-normal
`;

const Description = tiwi.text`
  max-w-[300px]
  text-xs
  text-secondary
  text-center
  whitespace-normal

  ${{
    spacing: {
      first: `mt-1`,
      roomier: `mt-1.5`,
    },
  }}
`;

const Action = tiwi.view`
  max-w-full

  ${{
    spacing: {
      first: `mt-3`,
      roomier: `mt-5`,
    },
  }}
`;

//
// Component.
//

export const EmptyState: FC<EmptyStateProps> = props => {
  const { spacing, title, description, balancedWidth, icon, isLoading, testID, children } = props;

  if (isLoading) {
    return <PaneLoading shouldWait testID={`${testID}-loading`} />;
  }
  return (
    <Layout $spacing={spacing} role="status" aria-label={title} testID={testID}>
      {icon !== undefined && (
        <Glyph role="none" $spacing={spacing}><Icon icon={icon} size={ICON_SIZE} stroke={ICON_STROKE} /></Glyph>
      )}
      <Title testID={`${testID}-title`}>{title}</Title>
      <Description $spacing={spacing} style={balancedWidth === undefined ? undefined : { w: balancedWidth }} testID={`${testID}-description`}>{description}</Description>
      {children !== undefined && <Action role="none" $spacing={spacing} testID={`${testID}-action`}>{children}</Action>}
    </Layout>
  );
};
