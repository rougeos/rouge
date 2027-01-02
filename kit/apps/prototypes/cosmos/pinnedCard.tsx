// A pinned tab with the tabs on the left: a small card at the top of the sidebar.
import type { FC } from "react";
import { Icon, Pressable, Spinner } from "@rouge-kit/components";
import type { Icon as IconData } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

//
// Props.
//

interface PinnedCardProps {
  readonly name: string;
  readonly icon: IconData;
  readonly isSelected: boolean;
  readonly isLoading: boolean;
  readonly testID: string;
  readonly onPress: () => void;
}

//
// Style.
//

const Card = tiwi(Pressable)`
  flex
  flex-col
  min-w-0
  items-center
  justify-center
  w-[70px]
  h-[52px]
  gap-1
  rounded-lg
  corner-continuous
  bg-fill-1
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

const Name = tiwi.text`
  max-w-[60px]
  text-[11px]
  leading-[14px]
  text-primary
  truncate
`;

//
// Component.
//

export const PinnedCard: FC<PinnedCardProps> = props => {
  const { name, icon, isSelected, isLoading, testID, onPress } = props;

  return (
    <Card label={t`Pinned Tab, ${name}`} $current={isSelected} isSelected={isSelected} testID={testID} onPress={onPress}>
      {isLoading ? <Spinner size={16} isImmediate isDecorative /> : <Icon icon={icon} size={18} />}
      <Name>{name}</Name>
    </Card>
  );
};
