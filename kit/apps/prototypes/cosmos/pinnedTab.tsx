// A pinned tab with the tabs across the top: its picture alone, before the tabs. The library's Tabs
// has no such tab, so it is drawn here, raised as Tabs raises the selected one.
import type { FC } from "react";
import { Icon, Pressable, Spinner, Tooltip } from "@rouge-kit/components";
import type { Icon as IconData } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface PinnedTabProps {
  /** The page's title, its own or the one it has gone on to. */
  readonly title: string;
  readonly icon: IconData;
  readonly isSelected: boolean;
  readonly isLoading: boolean;
  readonly testID: string;
  readonly onPress: () => void;
}

//
// Style.
//

const Tab = tiwi(Pressable)`
  flex
  flex-row
  min-w-0
  items-center
  justify-center
  w-8
  h-7
  rounded-md
  corner-continuous
  text-secondary
  active:bg-fill-3
  focus-visible:ring-2
  ring-focus-ring

  ${{
    current: `
      bg-surface-1
      dark:bg-fill-4
      text-primary
      shadow-xs
    `,
  }}
`;

//
// Component.
//

export const PinnedTab: FC<PinnedTabProps> = props => {
  const { title, icon, isSelected, isLoading, testID, onPress } = props;
  const label = t`Pinned Tab, ${title}`;

  return (
    <Tooltip label={label}>
      <Tab role="tab" label={label} $current={isSelected} isSelected={isSelected} testID={testID} onPress={onPress}>
        {isLoading ? <Spinner size={16} isImmediate isDecorative /> : <Icon icon={icon} size={14} />}
      </Tab>
    </Tooltip>
  );
};
