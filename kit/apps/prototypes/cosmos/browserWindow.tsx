// The browser's window, in either layout. The tabs, history, pinned tabs and bookmarks are the
// controller's and are the same in both, so that changing the layout keeps them.
import { useLayoutEffect, useRef, useState, type FC } from "react";
import { Back, Forward, useCommandHandler } from "@rouge-kit/commands";
import {
  Button, Column, CommandIconButton, Menu, Row, SegmentedControl, Spinner, Tabs, Toolbar, WindowContent, WindowFrame,
} from "@rouge-kit/components";
import { bookmark, globe, house, panelLeft, pin, pinOff, plus, rotateCw, x } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { native, type HostNode } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
// T2058, a trial: the library has no way yet to say that a bar's buttons are not white.
import { OnMaterial } from "../../../packages/components/src/material-context.ts";
import { AddressBar } from "./addressBar.tsx";
import { bookmarksOf } from "./bookmarks.ts";
import { BookmarkButtons } from "./bookmarkButtons.tsx";
import { CommandPalette, type Action } from "./commandPalette.tsx";
import {
  ArrowDown, ArrowLeft, ArrowRight, ArrowUp, CloseTab, NewTab, NextTab, OpenLocation, PreviousTab, Reload, ReopenTab,
  SavedPageAgain, StopLoading, ToggleBookmark, TogglePin, ToggleSidebar,
} from "./commands.ts";
import { PageView } from "./pageView.tsx";
import { PinnedTab } from "./pinnedTab.tsx";
import { ProfilePager } from "./profilePager.tsx";
import { ProfilePane } from "./profilePane.tsx";
import { SideTop } from "./sideTop.tsx";
import { SideWindow } from "./sideWindow.tsx";
import { typedPage } from "./typedPage.ts";
import type { Page, Profile, Tab } from "./types.ts";
import { useBrowser } from "./useBrowser.ts";

//
// Constants.
//

const WIDTH = 1080;
const HEIGHT = 700;
const SIDEBAR = 244;

//
// Props.
//

interface BrowserWindowProps {
  readonly pages: readonly Page[];
  readonly profiles: readonly Profile[];
  readonly isOnLeft: boolean;
  readonly isFullScreen: boolean;
  readonly isPaletteInitiallyOpen?: boolean;
  readonly previewFolder?: string;
  readonly previewSidebar?: "hidden" | "peeking";
  readonly previewLoads?: Readonly<Record<string, number>>;
}

//
// Style.
//

const Sidebar = tiwi(Column)`
  flex-1
  min-h-0
`;

const Footer = tiwi(Row)`
  shrink-0
  items-center
  justify-end
  gap-2
  p-2.5
`;

// The profiles, at the other end than the new tab's button.
const ProfileChoice = tiwi(Row)`
  flex-1
`;

const Pinned = tiwi(Row)`
  shrink-0
  items-center
  gap-0.5
`;

const Content = tiwi(Column)`
  flex-1
  min-h-0
`;

// Where the palette hangs from: a line of no height across the page's upper part.
const PaletteSpot = tiwi.view`
  absolute
  top-16
  start-0
  end-0
  h-0
`;

//
// Component.
//

export const BrowserWindow: FC<BrowserWindowProps> = props => {
  const { pages, profiles, isOnLeft, isFullScreen, isPaletteInitiallyOpen, previewFolder, previewSidebar, previewLoads = {} } = props;
  const browser = useBrowser(profiles, isOnLeft, previewLoads);
  const {
    profile, current, page, owner, openTabs, bookmark: saved, savedPage, tabOf, loadOf, reload, stop, selectProfile,
    stepProfile, selectTab, stepTab,
    openPinned, openBookmark, newTab, closeTab, reopenTab, visit, step, returnToSaved, togglePin, toggleBookmark,
  } = browser;
  const [expanded, setExpanded] = useState<Readonly<Record<string, readonly string[]>>>({});
  // Who has one profile is told nothing of profiles.
  const hasProfiles = profiles.length > 1;
  // The palette belongs to the profile and tab it opened on: another one has none (T2240).
  const here = `${profile.id}/${current.id}`;
  const [palette, setPalette] = useState<{ readonly at: string; readonly isForNewTab: boolean } | undefined>(
    isPaletteInitiallyOpen ? { at: here, isForNewTab: false } : undefined,
  );
  const [isSidebarHidden, setIsSidebarHidden] = useState(previewSidebar !== undefined);
  const [isPeeking, setIsPeeking] = useState(previewSidebar === "peeking");
  const address = useRef<HostNode>(null);
  const isAddressWanted = useRef(false);
  const isPaletteOpen = isOnLeft && palette?.at === here;
  const pinned = profile.pinned.find(item => item === owner);
  const index = browser.profiles.indexOf(profile);
  const load = loadOf(current);
  const isLoading = (tab: Tab | undefined) => loadOf(tab) !== undefined;
  const focusAddress = () => {
    if (address.current) {
      native.focus(address.current);
    }
  };
  // With the tabs across the top, a new tab starts in its address.
  useLayoutEffect(() => {
    if (isAddressWanted.current) {
      isAddressWanted.current = false;
      focusAddress();
    }
  }, [current.id]);

  const toggleSidebar = () => {
    setIsSidebarHidden(!isSidebarHidden);
    // Hidden by its own button it goes at once, with the pointer still there.
    setIsPeeking(false);
  };

  const startTab = () => {
    if (isOnLeft) {
      setPalette({ at: here, isForNewTab: true });
    } else {
      isAddressWanted.current = true;
      newTab(undefined);
    }
  };
  const go = (value: string) => {
    if (value.trim()) {
      const target = typedPage(value);
      visit(pages.find(item => item.address === target.address) ?? target);
    }
  };

  useCommandHandler(Back, () => step(-1), { isEnabled: current.index > 0 });
  useCommandHandler(Forward, () => step(1), { isEnabled: current.index + 1 < current.history.length });
  useCommandHandler(Reload, reload, { isEnabled: !!page });
  useCommandHandler(StopLoading, stop, { isEnabled: load !== undefined });
  useCommandHandler(OpenLocation, () => {
    if (isOnLeft) {
      setPalette({ at: here, isForNewTab: false });
    } else {
      focusAddress();
    }
  });
  useCommandHandler(SavedPageAgain, returnToSaved, { isEnabled: !!savedPage });
  useCommandHandler(ToggleBookmark, toggleBookmark, { isEnabled: !!page });
  useCommandHandler(ToggleSidebar, toggleSidebar, { isEnabled: isOnLeft });
  useCommandHandler(TogglePin, togglePin, { isEnabled: !!page, isChecked: !!pinned });
  useCommandHandler(NewTab, startTab);
  useCommandHandler(CloseTab, () => closeTab(current.id));
  useCommandHandler(ReopenTab, reopenTab, { isEnabled: profile.closed.length > 0 });
  useCommandHandler(PreviousTab, () => stepTab(-1));
  useCommandHandler(NextTab, () => stepTab(1));
  // Along the tabs to the next tab, across them to the next profile.
  const stepAcross = isOnLeft ? stepProfile : stepTab;
  const stepDown = isOnLeft ? stepTab : stepProfile;
  useCommandHandler(ArrowLeft, () => stepAcross(-1));
  useCommandHandler(ArrowRight, () => stepAcross(1));
  useCommandHandler(ArrowUp, () => stepDown(-1));
  useCommandHandler(ArrowDown, () => stepDown(1));

  const view = <PageView pages={pages} page={page} onVisit={visit} />;

  if (isOnLeft) {
    const isForNewTab = !!palette?.isForNewTab;
    const open = (target: Page) => isForNewTab ? newTab(target) : visit(target);
    const title = page?.title ?? t.string`New Tab`;
    const items = [
      ...profile.pinned.map(item => ({ item, kind: t.string`Pinned Tab`, run: () => openPinned(item.id) })),
      ...bookmarksOf(profile.bookmarks).map(item => ({ item, kind: t.string`Bookmark`, run: () => openBookmark(item.id) })),
    ];
    // A page that a tab, a pinned tab or a bookmark already offers is not listed a second time.
    const offered = new Set([
      ...openTabs.filter(tab => tab !== current).map(tab => tab.history[tab.index]?.address),
      ...items.filter(({ item }) => item !== owner).map(({ item }) => {
        const tab = tabOf(item.id);
        return (tab?.history[tab.index] ?? item.page).address;
      }),
    ]);
    const actions: Action[] = [
      // Opened on a page, the first row is that page: Return on the untouched address stays.
      ...(page && !isForNewTab
        ? [{ id: "here", icon: page.icon, title, detail: page.address, run: () => {} }] : []),
      ...openTabs.filter(tab => tab !== current).map(tab => {
        const target = tab.history[tab.index];
        return {
          id: `tab:${tab.id}`, icon: target?.icon ?? globe, title: target?.title ?? t.string`New Tab`,
          detail: t.string`Switch to Tab`, keywords: target?.address, run: () => selectTab(tab.id),
        };
      }),
      ...items.filter(({ item }) => item !== owner).map(({ item, kind, run }) => {
        const tab = tabOf(item.id);
        const target = tab?.history[tab.index] ?? item.page;
        return {
          id: `item:${item.id}`, icon: target.icon, title: target.title,
          detail: tab ? t.string`Switch to Tab · ${kind}` : kind,
          keywords: [item.name, target.address].join(" "), run,
        };
      }),
      { id: "new", icon: plus, title: t.string`New Tab`, detail: profile.name, run: () => setPalette({ at: here, isForNewTab: true }) },
      ...(savedPage ? [{
        id: `saved:${current.id}`, icon: house, title: t.string`Back to Saved Page`, detail: savedPage.title, run: returnToSaved,
      }] : []),
      ...(page ? [
        { id: `pin:${current.id}`, icon: pinned ? pinOff : pin, title: pinned ? t.string`Unpin Tab` : t.string`Pin Tab`, detail: title, run: togglePin },
        {
          id: `mark:${current.id}`, icon: bookmark, title: saved ? t.string`Remove Bookmark` : t.string`Bookmark This Page`,
          detail: title, run: toggleBookmark,
        },
      ] : []),
      {
        id: "sidebar", icon: panelLeft, title: isSidebarHidden ? t.string`Show Sidebar` : t.string`Hide Sidebar`,
        detail: t.string`Window`, run: toggleSidebar,
      },
      { id: `close:${current.id}`, icon: x, title: t.string`Close Tab`, detail: title, run: () => closeTab(current.id) },
      ...(profile.closed.length ? [{ id: "reopen", icon: rotateCw, title: t.string`Reopen Closed Tab`, detail: profile.name, run: reopenTab }] : []),
      ...browser.profiles.filter(item => item !== profile).map(item => ({
        id: `profile:${item.id}`, icon: item.icon, title: t.string`Switch to ${item.name}`, detail: t.string`Profile`,
        run: () => selectProfile(item.id),
      })),
      ...pages.filter(item => item !== page && !offered.has(item.address)).map(item => ({
        id: `page:${item.address}`, icon: item.icon, title: item.title, detail: item.address, run: () => open(item),
      })),
    ];

    const actionFor = (query: string): Action => {
      const typed = typedPage(query);
      const target = pages.find(item => item.address === typed.address) ?? typed;
      return {
        id: "typed", icon: typed.icon, title: target.title,
        detail: typed.kind === "search" ? t.string`Search with Google` : t.string`Open Address`, run: () => open(target),
      };
    };

    return (
      <SideWindow
        title={t`Cosmos`}
        width={WIDTH}
        height={HEIGHT}
        testID="cosmos"
        sidebarWidth={SIDEBAR}
        isSidebarHidden={isSidebarHidden}
        isPeeking={isPeeking}
        isFullScreen={isFullScreen}
        onPeekingChange={setIsPeeking}
        sidebar={
          <Sidebar role="navigation" aria-label={t`Sidebar`} style={{ w: SIDEBAR }}>
            <SideTop
              address={page?.address}
              load={load}
              isPaletteOpen={isPaletteOpen}
              isPeeking={isPeeking}
              onPressAddress={() => setPalette({ at: here, isForNewTab: false })}
            />
            <ProfilePager
              index={index}
              width={SIDEBAR}
              onStep={stepProfile}
              pages={browser.profiles.map(item => (
                <ProfilePane
                  key={item.id}
                  profile={item}
                  expanded={expanded[item.id] ?? item.expanded}
                  testID={`cosmos-${item.id}`}
                  isLoading={isLoading}
                  onOpenPinned={openPinned}
                  onOpenBookmark={openBookmark}
                  onSelectTab={selectTab}
                  onCloseTab={closeTab}
                  onExpandedChange={next => setExpanded({ ...expanded, [item.id]: next })}
                />
              ))}
            />
            <Footer role="none">
              {hasProfiles && (
                <ProfileChoice role="none">
                  <SegmentedControl
                    label={t`Profile`}
                    options={browser.profiles.map(item => ({ value: item.id, label: item.name, icon: item.icon, isIconOnly: true }))}
                    value={profile.id}
                    size="large"
                    testID="cosmos-profile"
                    onChange={selectProfile}
                  />
                </ProfileChoice>
              )}
              <CommandIconButton command={NewTab} icon={plus} size="large" testID="cosmos-new" />
            </Footer>
          </Sidebar>
        }
      >
        <Content role="none">
          {view}
          <PaletteSpot role="none" testID="cosmos-palette-spot" />
        </Content>
        {isPaletteOpen && (
          <CommandPalette
            key={`${here}/${isForNewTab}`}
            defaultQuery={isForNewTab ? "" : page?.address ?? ""}
            actions={actions}
            actionFor={actionFor}
            onClose={() => setPalette(undefined)}
          />
        )}
      </SideWindow>
    );
  }

  const tabs = openTabs.map(tab => {
    const target = tab.history[tab.index];
    return {
      id: tab.id, title: target?.title ?? t.string`New Tab`, icon: target?.icon ?? globe,
      leading: isLoading(tab) ? <Spinner size={16} isImmediate isDecorative /> : undefined,
      description: isLoading(tab) ? t`Loading` : undefined,
    };
  });

  return (
    <WindowFrame
      title={t`Cosmos`}
      width={WIDTH}
      height={HEIGHT}
      layout="unified"
      testID="cosmos"
      toolbar={
        <Toolbar label={t`Cosmos`}>
          {hasProfiles && (
            <Menu
              label={t`Profile`}
              testID="cosmos-profile"
              entries={browser.profiles.map(item => ({ value: item.id, label: item.name, icon: item.icon, isChecked: item === profile }))}
              trigger={<Button icon={profile.icon} label={t`Profile, ${profile.name}`}>{profile.name}</Button>}
              onAction={selectProfile}
            />
          )}
          <Pinned role="group" aria-label={t`Pinned Tabs`}>
            {profile.pinned.map(item => {
              const tab = tabOf(item.id);
              const target = tab?.history[tab.index] ?? item.page;
              return (
                <PinnedTab
                  key={item.id}
                  title={target.title}
                  icon={target.icon}
                  isSelected={pinned === item}
                  isLoading={isLoading(tab)}
                  testID={`cosmos-pinned-${item.id}`}
                  onPress={() => openPinned(item.id)}
                />
              );
            })}
          </Pinned>
          <Tabs
            label={t`Tabs`}
            tabs={tabs}
            selected={current.id}
            testID="cosmos-tabs"
            onSelect={selectTab}
            onClose={closeTab}
          />
          <OnMaterial.Provider value={false}>
            <CommandIconButton command={NewTab} icon={plus} testID="cosmos-new-tab" />
          </OnMaterial.Provider>
        </Toolbar>
      }
    >
      <Content role="none">
        <OnMaterial.Provider value={false}>
          <AddressBar
            key={here}
            address={page?.address ?? ""}
            isAway={!!savedPage}
            load={load}
            fieldRef={address}
            onGo={go}
          >
            <BookmarkButtons
              isBookmarked={!!saved}
              bookmarks={profile.bookmarks}
              previewFolder={previewFolder}
              onOpen={openBookmark}
            />
          </AddressBar>
        </OnMaterial.Provider>
        <WindowContent isAlone>{view}</WindowContent>
      </Content>
    </WindowFrame>
  );
};
