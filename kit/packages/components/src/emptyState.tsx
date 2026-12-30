// What a pane shows when it has nothing in it (T951): a title, and where they help an icon, one
// sentence and up to two buttons, in the middle of the pane. One quiet style for every app, also
// where something failed. While it is not known yet whether there is anything, it shows nothing
// for a moment and then a spinner, never the texts. It has no words of its own.
import type { FC, ReactNode } from "react";
import { tiwi } from "@rouge-kit/style";
import type { Icon as IconData } from "@rouge-kit/icons";
import type { Text } from "@rouge-kit/intl";
import { Column } from "./column.tsx";
import { Icon } from "./icon.tsx";
import { Row } from "./row.tsx";
import { Spinner } from "./spinner.tsx";

//
// Constants.
//

const ICON_SIZE = 32;
const ICON_STROKE = 1.25;

//
// Props.
//

export interface EmptyStateProps {
  /** Also the element's name to a screen reader. */
  readonly title: Text;
  /** One sentence: what will be here, how to get something here, or what went wrong. */
  readonly description?: Text;
  readonly icon?: IconData;
  /** It is not known yet whether there is anything. */
  readonly isLoading?: boolean;
  readonly testID?: string;
  /** Up to two Buttons, the last one primary where there are two. */
  readonly children?: ReactNode;
}

//
// Style.
//

// Scrolls only in a pane lower than its content, so that the buttons can still be reached.
const Layout = tiwi.scroll`
  w-full
  h-full
`;

const Sheet = tiwi(Column)`
  shrink-0
  w-full
  min-h-full
  items-center
  justify-center
  px-5
  py-8

  text-empty
`;

const Glyph = tiwi.view`
  shrink-0
  mb-3

  text-empty-icon
`;

const Title = tiwi.text`
  max-w-[300px]

  text-sm
  font-semibold
  text-center
  text-balance
  whitespace-normal
`;

const Description = tiwi.text`
  max-w-[300px]
  mt-1.5

  text-xs
  text-center
  text-balance
  whitespace-normal
`;

const Actions = tiwi(Row)`
  justify-center
  gap-2
  max-w-full
  mt-5
`;

const Waiting = tiwi(Column)`
  w-full
  h-full
  items-center
  justify-center

  text-secondary
`;

//
// Component.
//

export const EmptyState: FC<EmptyStateProps> = props => {
  const { title, description, icon, isLoading, testID = "empty-state", children } = props;

  if (isLoading) {
    return (
      <Waiting role="none">
        <Spinner testID={`${testID}-loading`} />
      </Waiting>
    );
  }
  return (
    <Layout role="none">
      <Sheet role="status" aria-label={title} aria-description={description} testID={testID}>
        {icon && (
          <Glyph role="none" testID={`${testID}-icon`}>
            <Icon icon={icon} size={ICON_SIZE} stroke={ICON_STROKE} />
          </Glyph>
        )}
        <Title testID={`${testID}-title`}>{title}</Title>
        {description && <Description testID={`${testID}-description`}>{description}</Description>}
        {children && (
          <Actions role="none" testID={`${testID}-actions`}>
            {children}
          </Actions>
        )}
      </Sheet>
    </Layout>
  );
};
