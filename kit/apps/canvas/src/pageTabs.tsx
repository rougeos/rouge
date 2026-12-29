// The pages a task's preview names, as tabs that are all seen, on as many lines as they need: one
// press goes to any of them, and going back and forth is two presses on the same two places (T2557).
// The words that every title begins with, up to a colon, are left out of what a tab shows.
import type { FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { Pressable } from "@rouge-kit/components";
import type { Item } from "./entries.ts";

//
// Props.
//

interface PageTabsProps {
  readonly items: readonly Item[];
  readonly current: string | undefined;
  readonly onSelect: (id: string) => void;
}

//
// Style.
//

const Layout = tiwi.view`
  flex
  flex-row
  flex-wrap
  gap-1
  px-3
  pb-2
  bg-surface-1
`;

const Tab = tiwi(Pressable)`
  flex
  flex-row
  items-center
  min-w-0
  max-w-full
  h-6
  px-2
  rounded-md
  corner-continuous

  bg-fill-1
  active:bg-fill-3

  focus-visible:ring-2
  ring-focus-ring

  ${{
    selected: `
      bg-accent
      active:bg-accent-active
    `,
  }}
`;

const Label = tiwi.text`
  min-w-0
  text-xs
  truncate

  ${{
    tone: {
      rest: `text-secondary`,
      selected: `text-on-accent`,
    },
  }}
`;

//
// Component.
//

export const PageTabs: FC<PageTabsProps> = props => {
  const { items, current, onSelect } = props;
  const [first = ""] = items.map((it) => it.title);
  const prefix = first.slice(0, first.indexOf(": ") + 2);
  const skipped = first.includes(": ") && items.every((it) => it.title.startsWith(prefix)) ? prefix.length : 0;

  return (
    <Layout role="tablist" aria-label="Entry" focusGroup focusFollows testID="focus-entries">
      {items.map((it) => (
        <Tab key={it.id} label={it.title} role="tab" isSelected={it.id === current} $selected={it.id === current} testID={`focus-entries-${it.id}`} onPress={() => onSelect(it.id)}>
          <Label $tone={it.id === current ? "selected" : "rest"}>{it.title.slice(skipped)}</Label>
        </Tab>
      ))}
    </Layout>
  );
};
