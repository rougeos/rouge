// What a pane shows when it has nothing in it (T951): a title, one sentence, and where they help an
// icon and one action. Two looks, for the owner to choose from; the one chosen becomes the
// library's control and the prop `look` goes.
import type { FC, ReactNode } from "react";
import { Column, Icon } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import type { Icon as IconData } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { PaneLoading } from "./paneLoading.tsx";

//
// Types.
//

export type EmptyStateLook = "quiet" | "titled";

//
// Constants.
//

const ICON = { quiet: { size: 32, stroke: 1.25 }, titled: { size: 48, stroke: 1 } };

//
// Props.
//

interface EmptyStateProps {
  readonly look: EmptyStateLook;
  readonly title: Text;
  /** One sentence: what will be here, or how to get something here. */
  readonly description: Text;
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
  px-5
  py-6
`;

const Glyph = tiwi.view`
  shrink-0
  text-tertiary

  ${{
    look: {
      quiet: `mb-2`,
      titled: `mb-3`,
    },
  }}
`;

const Title = tiwi.text`
  font-semibold
  text-center
  whitespace-normal

  ${{
    look: {
      quiet: `
        max-w-[280px]
        text-sm
        text-secondary
      `,
      titled: `
        max-w-[340px]
        text-xl
        text-primary
      `,
    },
  }}
`;

const Description = tiwi.text`
  text-xs
  text-secondary
  text-center
  whitespace-normal

  ${{
    look: {
      quiet: `
        max-w-[280px]
        mt-0.5
      `,
      titled: `
        max-w-[320px]
        mt-1.5
      `,
    },
  }}
`;

const Action = tiwi.view`
  max-w-full

  ${{
    look: {
      quiet: `mt-3`,
      titled: `mt-4`,
    },
  }}
`;

//
// Component.
//

export const EmptyState: FC<EmptyStateProps> = props => {
  const { look, title, description, icon, isLoading, testID, children } = props;

  if (isLoading) {
    return <PaneLoading shouldWait testID={`${testID}-loading`} />;
  }
  return (
    <Layout role="status" aria-label={title} testID={testID}>
      {icon !== undefined && (
        <Glyph role="none" $look={look}><Icon icon={icon} size={ICON[look].size} stroke={ICON[look].stroke} /></Glyph>
      )}
      <Title $look={look} testID={`${testID}-title`}>{title}</Title>
      <Description $look={look} testID={`${testID}-description`}>{description}</Description>
      {children !== undefined && <Action role="none" $look={look} testID={`${testID}-action`}>{children}</Action>}
    </Layout>
  );
};
