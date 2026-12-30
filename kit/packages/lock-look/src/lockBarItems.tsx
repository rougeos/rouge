// What stands in the lock screen's bar. A status is a sign: it opens nothing, so it has no press, no
// focus and no button's role; one without a text says its name in a tooltip.
import { Fragment, useContext, type FC } from "react";
import { Button, Icon, IconButton, Menu, Pressable, PressableContext, Row, Text, Tooltip, type MenuEntry } from "@rouge-kit/components";
import type { KeyDownEvent } from "@rouge-kit/react";
import type { Icon as IconData } from "@rouge-kit/icons";
import type { Text as Label } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { BarLook } from "./barLook.ts";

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
      /** The trigger is there, and opens nothing now. */
      readonly isDisabled?: boolean;
      readonly entries: MenuEntry[];
      readonly onAction: (value: string) => void;
    }
);

/** The bar's keys, where its surface never has the keyboard and is told of them (the locked screen). Items
 *  go by their `testID`. */
export interface LockBarKeys {
  /** The item that they are on. */
  readonly stop: string | undefined;
  /** Each new number opens the menu of `stop`, or closes it. */
  readonly request: { readonly stop: string; readonly number: number } | undefined;
  /** Where the open menu puts its key handler. */
  readonly menuKeys: { current: ((e: Pick<KeyDownEvent, "key">) => void) | null };
  /** The element that fills the surface: the menus are drawn inside it. */
  readonly room: string;
  readonly onOpenChange: (stop: string, isOpen: boolean) => void;
  /** The value of the entry marked in the open menu, for what is said of it. */
  readonly onHighlight?: (value: string | undefined) => void;
}

//
// Props.
//

interface LockBarItemsProps {
  readonly items: readonly LockBarItem[];
  readonly keys?: LockBarKeys;
  /** Nobody sees it: a menu's button is there and opens nothing. */
  readonly isResting?: boolean;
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

// The softer looks' words (the keyboard's layout): the library's own button keeps a ground, and its one
// without a ground writes in the secondary ink, which does not read on these.
const Word = tiwi(Pressable)`
  flex
  items-center
  h-6
  px-2.5
  rounded-full
  text-primary
  active:bg-fill-3
  open:bg-fill-3
  focus-visible:ring-2
  ring-focus-ring
`;

//
// Component.
//

export const LockBarItems: FC<LockBarItemsProps> = props => {
  const { items, keys, isResting } = props;
  const { kind, pressed } = useContext(BarLook);
  // The softer looks have no ground under a button until it is pressed.
  const isBare = (kind !== "today" && kind !== "approved");
  const forced = (testID: string) => (pressed === testID ? ["press" as const] : undefined);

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
          return (
            <PressableContext.Provider key={item.testID} value={{ hasKeys: keys?.stop === item.testID }}>
              <IconButton icon={item.icon} label={item.label} isBare={isBare} isRound testID={item.testID} forceState={forced(item.testID)} onPress={item.onPress} />
            </PressableContext.Provider>
          );
        }
        const name = item.triggerLabel ?? item.label;
        const trigger = typeof item.trigger !== "string"
          ? <IconButton icon={item.trigger} label={name} isBare={isBare} isRound isDisabled={item.isDisabled} forceState={forced(item.testID)} />
          : isBare
            ? <Word label={name} isDisabled={item.isDisabled} forceState={forced(item.testID)}><Text role="none">{item.trigger}</Text></Word>
            : <Button isPill label={name} isDisabled={item.isDisabled}>{item.trigger}</Button>;
        return isResting ? <Fragment key={item.testID}>{trigger}</Fragment> : (
          <Menu
            key={item.testID}
            label={item.label}
            align="end"
            entries={item.entries}
            openRequest={keys?.request?.stop === item.testID ? keys.request.number : undefined}
            keysTo={keys?.menuKeys}
            hasKeys={keys?.stop === item.testID}
            within={keys?.room}
            testID={item.testID}
            trigger={trigger}
            onAction={item.onAction}
            onOpenChange={keys && (isOpen => keys.onOpenChange(item.testID, isOpen))}
            onHighlight={keys?.onHighlight}
          />
        );
      })}
    </>
  );
};
