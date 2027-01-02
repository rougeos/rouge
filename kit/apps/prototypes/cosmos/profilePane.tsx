// One profile's page of the sidebar: the pinned tabs' cards, the bookmark tree, and the open tabs.
// An open bookmark is its own tab: its row takes the page's title and is not listed again.
import type { FC } from "react";
import { Column, Row, Sidebar, type SidebarItem } from "@rouge-kit/components";
import { folder, folderOpen, globe, x } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { holdersOf } from "./bookmarks.ts";
import { PinnedCard } from "./pinnedCard.tsx";
import type { Bookmark, Profile, Tab } from "./types.ts";

//
// Props.
//

interface ProfilePaneProps {
  readonly profile: Profile;
  readonly expanded: readonly string[];
  readonly testID: string;
  readonly isLoading: (tab: Tab | undefined) => boolean;
  readonly onOpenPinned: (item: string) => void;
  readonly onOpenBookmark: (item: string) => void;
  readonly onSelectTab: (tab: string) => void;
  readonly onCloseTab: (tab: string) => void;
  readonly onExpandedChange: (expanded: readonly string[]) => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  flex-1
  min-h-0
  gap-3
`;

const Cards = tiwi(Row)`
  shrink-0
  flex-wrap
  gap-1.5
  px-2.5
`;

//
// Component.
//

export const ProfilePane: FC<ProfilePaneProps> = props => {
  const { profile, expanded, testID, isLoading, onOpenPinned, onOpenBookmark, onSelectTab, onCloseTab, onExpandedChange } = props;
  const holders = holdersOf(profile, true);
  const current = profile.tabs.find(tab => tab.id === profile.current)!;
  const owner = holders.find(item => item.id === current.owner);
  const tabOf = (item: string) => profile.tabs.find(tab => tab.owner === item);
  const folders = new Set<string>();
  const rows = (items: readonly Bookmark[]): SidebarItem[] => items.map(item => {
    if ("children" in item) {
      folders.add(item.id);
      return { id: item.id, label: item.name, icon: expanded.includes(item.id) ? folderOpen : folder, children: rows(item.children), actions: [] };
    }
    const tab = tabOf(item.id);
    const page = tab?.history[tab.index] ?? item.page;
    return {
      id: item.id, label: page.title, icon: page.icon, isLoading: isLoading(tab), actions: tab ? ["close"] : [],
      tooltip: page === item.page ? undefined : t`Bookmarked page: ${item.name}`,
    };
  });

  return (
    <Layout role="none">
      <Cards role="group" aria-label={t`Pinned Tabs`}>
        {profile.pinned.map(item => {
          const tab = tabOf(item.id);
          return (
            <PinnedCard
              key={item.id}
              name={item.name}
              icon={(tab?.history[tab.index] ?? item.page).icon}
              isSelected={owner === item}
              isLoading={isLoading(tab)}
              testID={`${testID}-pinned-${item.id}`}
              onPress={() => onOpenPinned(item.id)}
            />
          );
        })}
      </Cards>
      <Sidebar
        label={t`Bookmarks and Tabs`}
        sections={[
          { id: "bookmarks", title: t`Bookmarks`, items: rows(profile.bookmarks) },
          {
            id: "tabs", title: t`Tabs`,
            items: profile.tabs.filter(tab => !holders.some(item => item.id === tab.owner)).map(tab => {
              const page = tab.history[tab.index];
              return { id: tab.id, label: page?.title ?? t`New Tab`, icon: page?.icon ?? globe, isLoading: isLoading(tab) };
            }),
          },
        ]}
        selected={profile.pinned.some(item => item === owner) ? null : owner?.id ?? current.id}
        expanded={expanded}
        actions={[{ id: "close", label: item => t`Close ${item.label}`, icon: x }]}
        actionsShown="selected"
        initialScroll={{ visible: owner?.id ?? current.id }}
        className="flex-1"
        testID={`${testID}-list`}
        onSelect={id => {
          if (folders.has(id)) {
            onExpandedChange(expanded.includes(id) ? expanded.filter(item => item !== id) : [...expanded, id]);
          } else if (holders.some(item => item.id === id)) {
            onOpenBookmark(id);
          } else {
            onSelectTab(id);
          }
        }}
        onExpandedChange={onExpandedChange}
        onAction={row => onCloseTab(tabOf(row)?.id ?? row)}
      />
    </Layout>
  );
};
