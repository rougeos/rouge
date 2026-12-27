// What a pane shows when it has nothing in it (T951): an icon, a title, and where they help one
// sentence and an action. One quiet style for every app, and for a folder that could not be opened
// too (the owner). The icon's ink is still being chosen; the one chosen stays, and `iconInk` goes.
import type { FC, ReactNode } from "react";
import { Column, Icon } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import type { Icon as IconData } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { PaneLoading } from "./paneLoading.tsx";

//
// Types.
//

export type EmptyStateIconInk = "before" | "now" | "stronger";

//
// Constants.
//

const ICON_SIZE = 32;
const ICON_STROKE = 1.25;

//
// Props.
//

interface EmptyStateProps {
  readonly iconInk?: EmptyStateIconInk;
  readonly title: Text;
  /** One sentence: what will be here, how to get something here, or what went wrong. */
  readonly description?: Text;
  /** Where the sentence wraps, so that its lines come out about equally long. Worked out by hand for
   *  this prototype: the toolkit cannot balance lines yet (T1602). */
  readonly balancedWidth?: number;
  readonly icon?: IconData;
  /** It is not known yet whether there is anything: a busy sign after a moment, never the texts. */
  readonly isLoading?: boolean;
  readonly testID: string;
  /** The action, a Button; two side by side where there are two ways out. */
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
  py-8
`;

const Glyph = tiwi.view`
  shrink-0
  mb-3

  ${{
    ink: {
      before: `text-tertiary`,
      now: `
        text-black/42
        dark:text-white/42
      `,
      stronger: `
        text-black/50
        dark:text-white/50
      `,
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
  mt-1.5
  text-xs
  text-secondary
  text-center
  whitespace-normal
`;

const Action = tiwi.view`
  max-w-full
  mt-5
`;

//
// Component.
//

export const EmptyState: FC<EmptyStateProps> = props => {
  const { iconInk = "now", title, description, balancedWidth, icon, isLoading, testID, children } = props;

  if (isLoading) {
    return <PaneLoading shouldWait testID={`${testID}-loading`} />;
  }
  return (
    <Layout role="status" aria-label={title} testID={testID}>
      {icon !== undefined && (
        <Glyph role="none" $ink={iconInk}><Icon icon={icon} size={ICON_SIZE} stroke={ICON_STROKE} /></Glyph>
      )}
      <Title testID={`${testID}-title`}>{title}</Title>
      {description !== undefined && (
        <Description style={balancedWidth === undefined ? undefined : { w: balancedWidth }} testID={`${testID}-description`}>
          {description}
        </Description>
      )}
      {children !== undefined && <Action role="none" testID={`${testID}-action`}>{children}</Action>}
    </Layout>
  );
};
