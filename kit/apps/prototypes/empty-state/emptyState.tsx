// What a pane shows when it has nothing in it (T951): an icon, a title, and where they help one
// sentence and an action. One quiet style for every app, and for a folder that could not be opened
// too (the owner). How strong the icon and the texts are is still being chosen: the step chosen
// stays, and `strength` goes.
import type { FC, ReactNode } from "react";
import { Column, Icon } from "@rouge-kit/components";
import type { Text } from "@rouge-kit/intl";
import type { Icon as IconData } from "@rouge-kit/icons";
import { tiwi } from "@rouge-kit/style";
import { PaneLoading } from "./paneLoading.tsx";

//
// Types.
//

/** A step of the scale: 1 is iteration 4's strengths, 6 is all at 100%. */
export type EmptyStateStrength = "1" | "2" | "3" | "4" | "5" | "6";

//
// Constants.
//

const ICON_SIZE = 32;
const ICON_STROKE = 1.25;

//
// Props.
//

interface EmptyStateProps {
  readonly strength?: EmptyStateStrength;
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
    strength: {
      "1": `
        text-black/42
        dark:text-white/42
      `,
      "2": `
        text-black/54
        dark:text-white/54
      `,
      "3": `
        text-black/65
        dark:text-white/65
      `,
      "4": `
        text-black/77
        dark:text-white/77
      `,
      "5": `
        text-black/88
        dark:text-white/88
      `,
      "6": `
        text-black
        dark:text-white
      `,
    },
  }}
`;

const Title = tiwi.text`
  max-w-[300px]
  text-sm
  font-semibold
  text-center
  whitespace-normal

  ${{
    strength: {
      "1": `text-secondary`,
      "2": `
        text-black/66
        dark:text-white/66
      `,
      "3": `
        text-black/75
        dark:text-white/75
      `,
      "4": `
        text-black/83
        dark:text-white/83
      `,
      "5": `
        text-black/92
        dark:text-white/92
      `,
      "6": `
        text-black
        dark:text-white
      `,
    },
  }}
`;

const Description = tiwi.text`
  max-w-[300px]
  mt-1.5
  text-xs
  text-center
  whitespace-normal

  ${{
    strength: {
      "1": `text-secondary`,
      "2": `
        text-black/66
        dark:text-white/66
      `,
      "3": `
        text-black/75
        dark:text-white/75
      `,
      "4": `
        text-black/83
        dark:text-white/83
      `,
      "5": `
        text-black/92
        dark:text-white/92
      `,
      "6": `
        text-black
        dark:text-white
      `,
    },
  }}
`;

const Action = tiwi.view`
  max-w-full
  mt-5
`;

//
// Component.
//

export const EmptyState: FC<EmptyStateProps> = props => {
  const { strength = "1", title, description, balancedWidth, icon, isLoading, testID, children } = props;

  if (isLoading) {
    return <PaneLoading shouldWait testID={`${testID}-loading`} />;
  }
  return (
    <Layout role="status" aria-label={title} testID={testID}>
      {icon !== undefined && (
        <Glyph role="none" $strength={strength}><Icon icon={icon} size={ICON_SIZE} stroke={ICON_STROKE} /></Glyph>
      )}
      <Title $strength={strength} testID={`${testID}-title`}>{title}</Title>
      {description !== undefined && (
        <Description $strength={strength} style={balancedWidth === undefined ? undefined : { w: balancedWidth }} testID={`${testID}-description`}>
          {description}
        </Description>
      )}
      {children !== undefined && <Action role="none" testID={`${testID}-action`}>{children}</Action>}
    </Layout>
  );
};
