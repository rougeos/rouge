import { useEffect, useRef, useState } from "react";
import { controller } from "@rouge-kit/react";
import { bookmarksOf, holdersOf, withoutBookmark } from "./bookmarks.ts";
import type { Page, Profile, SavedPage, Tab } from "./types.ts";

//
// Constants.
//

/** How far a made-up page is, and when. */
const LOADING = [[0, 0.15], [300, 0.4], [900, 0.65], [1700, 0.85], [2600, 1]] as const;
const LOADED_AFTER_MS = 3100;

//
// Types.
//

export interface BrowserController {
  readonly profiles: readonly Profile[];
  readonly profile: Profile;
  readonly current: Tab;
  readonly page?: Page;
  /** The pinned tab or bookmark that the current tab is, if it is one. */
  readonly owner?: SavedPage;
  /** The tabs that are no pinned tab's and no bookmark's. */
  readonly openTabs: readonly Tab[];
  /** The current page is bookmarked. */
  readonly bookmark?: SavedPage;
  /** The saved page of the pinned tab or bookmark, when its tab has gone on to another. */
  readonly savedPage?: Page;
  readonly tabOf: (item: string) => Tab | undefined;
  /** How far the tab's page is, 0 to 1, while it loads. */
  readonly loadOf: (tab: Tab | undefined) => number | undefined;
  readonly reload: () => void;
  readonly stop: () => void;
  readonly selectProfile: (profile: string) => void;
  readonly stepProfile: (by: -1 | 1) => void;
  readonly selectTab: (tab: string) => void;
  /** The next open tab as they are listed, and around at the end. */
  readonly stepTab: (by: -1 | 1) => void;
  readonly openPinned: (item: string) => void;
  readonly openBookmark: (item: string) => void;
  readonly newTab: (page: Page | undefined) => void;
  readonly closeTab: (tab: string) => void;
  readonly reopenTab: () => void;
  readonly visit: (page: Page) => void;
  readonly step: (by: -1 | 1) => void;
  readonly returnToSaved: () => void;
  readonly togglePin: () => void;
  readonly toggleBookmark: () => void;
}

//
// Controller.
//

// Pinned tabs always hold their tab. Bookmarks do so with the tabs on the left; across the top they
// are ordinary bookmarks. A tab keeps its bookmark either way, so that switching back joins them.
export const useBrowser = controller(function useBrowser(
  initial: readonly Profile[], areBookmarksPersistent: boolean, initialLoads: Readonly<Record<string, number>>,
): BrowserController {
  const [profiles, setProfiles] = useState(initial);
  const [selected, setSelected] = useState(initial[0].id);
  const [serial, setSerial] = useState(1);
  const [loads, setLoads] = useState<Readonly<Record<string, number | undefined>>>(initialLoads);
  const timers = useRef(new Map<string, NodeJS.Timeout[]>());
  useEffect(() => () => timers.current.forEach(list => list.forEach(clearTimeout)), []);
  const profile = profiles.find(item => item.id === selected)!;
  const current = profile.tabs.find(tab => tab.id === profile.current)!;
  const page = current.history[current.index];
  const bookmarks = bookmarksOf(profile.bookmarks);
  const holders = holdersOf(profile, areBookmarksPersistent);
  const holderOf = (tab: Tab) => holders.find(item => item.id === tab.owner);
  const owner = holderOf(current);
  const openTabs = profile.tabs.filter(tab => !holderOf(tab));
  const bookmark = bookmarks.find(item => item.id === current.owner) ?? bookmarks.find(item => item.page === page);
  const savedPage = owner && owner.page !== page ? owner.page : undefined;
  const tabOf = (item: string) => holders.some(holder => holder.id === item)
    ? profile.tabs.find(tab => tab.owner === item) : undefined;

  const change = (patch: Partial<Profile>) => {
    setProfiles(profiles.map(item => item === profile ? { ...profile, ...patch } : item));
  };
  const update = (patch: Partial<Tab>) => {
    change({ tabs: profile.tabs.map(tab => tab === current ? { ...current, ...patch } : tab) });
  };
  const settle = (tab: string) => {
    timers.current.get(tab)?.forEach(clearTimeout);
    timers.current.delete(tab);
    setLoads(all => ({ ...all, [tab]: undefined }));
  };
  const load = (tab: string) => {
    settle(tab);
    timers.current.set(tab, [
      ...LOADING.map(([after, share]) => setTimeout(() => setLoads(all => ({ ...all, [tab]: share })), after)),
      setTimeout(() => settle(tab), LOADED_AFTER_MS),
    ]);
  };
  const add = (history: readonly Page[], item: string | undefined) => {
    const id = `new-${serial}`;
    setSerial(serial + 1);
    change({ current: id, tabs: [...profile.tabs, { id, history, index: history.length - 1, owner: item }] });
    if (history.length) {
      load(id);
    }
  };
  const openSaved = (saved: SavedPage) => {
    const live = tabOf(saved.id);
    if (live) {
      change({ current: live.id });
    } else {
      add([saved.page], holders.includes(saved) ? saved.id : undefined);
    }
  };

  return {
    profiles, profile, current, page, owner, openTabs, bookmark, savedPage, tabOf,
    loadOf: tab => tab && loads[tab.id],
    reload: () => load(current.id),
    stop: () => settle(current.id),
    selectProfile: setSelected,
    stepProfile: by => {
      const next = profiles[profiles.indexOf(profile) + by];
      if (next) {
        setSelected(next.id);
      }
    },
    selectTab: id => change({ current: id }),
    stepTab: by => {
      const listed = [...holders.flatMap(item => tabOf(item.id) ?? []), ...openTabs];
      change({ current: listed[(listed.indexOf(current) + by + listed.length) % listed.length].id });
    },
    openPinned: id => openSaved(profile.pinned.find(item => item.id === id)!),
    openBookmark: id => openSaved(bookmarks.find(item => item.id === id)!),
    newTab: target => add(target ? [target] : [], undefined),
    closeTab: id => {
      const closed = profile.tabs.find(tab => tab.id === id);
      // A blank tab that is the only one stays: there would be nothing else to show.
      if (!closed || (profile.tabs.length === 1 && !closed.history.length)) {
        return;
      }
      const tabs = profile.tabs.filter(tab => tab !== closed);
      const at = openTabs.indexOf(closed);
      const remaining = openTabs.filter(tab => tab !== closed);
      let next = current.id === id
        ? (remaining[Math.min(Math.max(at, 0), remaining.length - 1)] ?? tabs[tabs.length - 1])?.id
        : current.id;
      if (!next) {
        next = `new-${serial}`;
        setSerial(serial + 1);
        tabs.push({ id: next, history: [], index: -1 });
      }
      change({ current: next, tabs, closed: closed.history.length ? [...profile.closed, closed] : profile.closed });
    },
    reopenTab: () => {
      const last = profile.closed[profile.closed.length - 1];
      if (!last) {
        return;
      }
      // Its pinned tab or bookmark may have opened another since.
      const isTaken = profile.tabs.some(tab => tab.owner && tab.owner === last.owner);
      change({
        current: last.id,
        tabs: [...profile.tabs, isTaken ? { ...last, owner: undefined } : last],
        closed: profile.closed.slice(0, -1),
      });
    },
    visit: target => {
      if (target !== page) {
        update({ history: [...current.history.slice(0, current.index + 1), target], index: current.index + 1 });
        load(current.id);
      }
    },
    step: by => {
      const index = current.index + by;
      if (current.history[index]) {
        update({ index });
        load(current.id);
      }
    },
    returnToSaved: () => {
      if (savedPage) {
        update({ history: [...current.history.slice(0, current.index + 1), savedPage], index: current.index + 1 });
        load(current.id);
      }
    },
    togglePin: () => {
      const pin = profile.pinned.find(item => item.id === current.owner);
      if (pin) {
        change({
          pinned: profile.pinned.filter(item => item !== pin),
          tabs: profile.tabs.map(tab => tab === current ? { ...current, owner: undefined } : tab),
        });
      } else if (page) {
        const id = `pin-${serial}`;
        setSerial(serial + 1);
        change({
          pinned: [...profile.pinned, { id, name: page.section, page }],
          tabs: profile.tabs.map(tab => tab === current ? { ...current, owner: id } : tab),
        });
      }
    },
    toggleBookmark: () => {
      if (bookmark) {
        change({
          bookmarks: withoutBookmark(profile.bookmarks, bookmark.id),
          tabs: profile.tabs.map(tab => tab.owner === bookmark.id ? { ...tab, owner: undefined } : tab),
        });
      } else if (page) {
        const id = `bookmark-${serial}`;
        setSerial(serial + 1);
        const joins = areBookmarksPersistent && !owner;
        change({
          bookmarks: [...profile.bookmarks, { id, name: page.title, page }],
          tabs: joins ? profile.tabs.map(tab => tab === current ? { ...current, owner: id } : tab) : profile.tabs,
        });
      }
    },
  };
});
