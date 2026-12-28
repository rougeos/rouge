// What stands in the lock screen's bar. A status is a sign: it opens nothing, so it has no press, no
// focus and no button's role; one without a text says its name in a tooltip.
import type { FC } from "react";
import { Button, Icon, IconButton, Menu, Row, Text, Tooltip, type MenuEntry } from "@rouge-kit/components";
import type { Icon as IconData } from "@rouge-kit/icons";
import type { Text as Label } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";

//
// Types.
//

interface Named {
  readonly testID: string;
  readonly label: Label;
}

export type LockBarItem = Named & (
  | { readonly kind: "status"; readonly icon: IconData; readonly text?: Label }
  | { readonly kind: "button"; readonly icon: IconData; readonly onPress: () => void }
  | {
      readonly kind: "menu";
      readonly trigger: IconData | string;
      /** The trigger's name where it says more than the menu's: "Wi-Fi: Home". */
      readonly triggerLabel?: Label;
      readonly entries: MenuEntry[];
      readonly onAction: (value: string) => void;
    }
);

//
// Props.
//

interface LockBarItemsProps {
  readonly items: readonly LockBarItem[];
}

//
// Style.
//

// 12 pt before it, 4 after (T310).
const Status = tiwi(Row)`
  items-center
  gap-1.5
  ps-3
  pe-1
  h-6
  text-primary
`;

//
// Component.
//

export const LockBarItems: FC<LockBarItemsProps> = props => {
  const { items } = props;

  return (
    <>
      {items.map(item => {
        if (item.kind === "status") {
          return item.text ? (
            <Status key={item.testID} role="image" aria-label={item.label} testID={item.testID}>
              <Icon icon={item.icon} size={16} stroke={1.75} />
              <Text role="none">{item.text}</Text>
            </Status>
          ) : (
            <Tooltip key={item.testID} label={item.label} side="bottom" testID={item.testID}>
              <Status role="image" aria-label={item.label}><Icon icon={item.icon} size={16} stroke={1.75} /></Status>
            </Tooltip>
          );
        }
        if (item.kind === "button") {
          return <IconButton key={item.testID} icon={item.icon} label={item.label} isRound testID={item.testID} onPress={item.onPress} />;
        }
        const name = item.triggerLabel ?? item.label;
        return (
          <Menu
            key={item.testID}
            label={item.label}
            align="end"
            entries={item.entries}
            testID={item.testID}
            trigger={typeof item.trigger === "string"
              ? <Button isPill label={name}>{item.trigger}</Button>
              : <IconButton icon={item.trigger} label={name} isRound />}
            onAction={item.onAction}
          />
        );
      })}
    </>
  );
};
