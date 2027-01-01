// The Settings prototype (T372): one window that draws any of the candidate organizations
// (structures.ts) over the same settings (catalog.ts). With a sidebar: the areas in it, the chosen
// area's page at the right, and the search field at the top of the window, at the right. With a home
// page: the search field over a page of what is used every day, what needs a look and every area as
// a tile; an area is gone into, and Back comes home.
//
// Search is the first way in: typing anywhere in the window, with nothing clicked, goes into the
// search field, and every key shows the results at once (search.ts), where the page was. A result
// opens its area (and the thing, when it is a step further in) with the setting marked; Return
// opens the first. Escape clears the search.
//
// What is fake: every value starts from the catalog and lives in memory; the system's state is
// a made-up laptop (useSystem.ts); rows that go to a page not drawn yet (a network's details,
// keyboard shortcuts, learned words) do nothing; nothing is applied to the system.
import { useEffect, useMemo, useRef, useState, type FC } from "react";
import { native, type HostNode, type KeyDownEvent, type ScrollPlace } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Back, CommandWindow, defineShortcuts, Forward, STANDARD_ALTERNATES, STANDARD_SHORTCUTS, useCommandRegistry } from "@rouge-kit/commands";
import { PageCommands } from "./pageCommands.tsx";
import { usePagePlace, type Place } from "./usePagePlace.ts";
import { NavigationButtons, CrossFade, SearchField, SegmentedControl, Sidebar, SplitView, WindowContent, WindowFrame, WindowHeader, type SidebarSection } from "@rouge-kit/components";
import { placedOf, thingOf, type ThingId } from "./catalog.ts";
import { searchSettings, searchThings } from "./search.ts";
import { areasOf, pagePartsOf, partsOf, STRUCTURES, tabHolding, tabsOf, type Area, type Block, type PageLayout, type Structure, type StructureId } from "./structures.ts";
import { homeOf } from "./test-list.ts";
import { useSettingValues, type SettingValue } from "./useSettingValues.ts";
import { hasShown, isShown, summaryOf, titleOf } from "./shown.ts";
import { useBatteryStatus } from "./useBatteryStatus.ts";
import { RowWidthContext } from "./useRowWidth.ts";
import { ScreensContext, useScreens } from "./useScreens.ts";
import { useSystem } from "./useSystem.ts";
import { AppPage } from "./appPage.tsx";
import { AgentPage } from "./agentPage.tsx";
import { AgentViewContext } from "./agent-view.ts";
import { HomePage } from "./homePage.tsx";
import { PinnedTabs } from "./pinnedTabs.tsx";
import { SwipeArrow } from "../back-swipe/swipeArrow.tsx";
import { useSwipe, type SwipeValues } from "../back-swipe/useSwipe.ts";
import { RoomPage } from "./roomPage.tsx";
import { ScreenViewContext } from "./screen-view.ts";
import { SearchResults } from "./searchResults.tsx";
import { strings } from "./strings.ts";
import { StorageRoom } from "./storageRoom.tsx";
import { storageTitle } from "../../../../apps/settings/src/storageTitle.ts";
import { useStorage } from "../../../../apps/settings/src/useStorage.ts";

//
// Types.
//

//
// Props.
//

export interface SettingsProps {
  /** One of the candidates, or the leading one with a choice made another way (structures.ts). */
  readonly structure: StructureId | Structure;
  /** How an area of several parts shows them; the structure's own way when left out. */
  readonly layout?: PageLayout;
  readonly initialPlace?: Place;
  readonly initialQuery?: string;
  readonly initialMark?: string;
  /** Where the page is scrolled to when the window opens, in points (a canvas entry's). */
  readonly initialScroll?: number;
  /** The page under the tabs cross-fades as well as their labels (to judge by hand). */
  readonly isPageCrossFaded?: boolean;
  /** Values that differ from the catalog's at the start (the chart's range, a chosen hour). */
  readonly initialValues?: Readonly<Record<string, SettingValue>>;
  readonly width?: number;
  readonly height?: number;
  readonly isAppWindow?: boolean;
  /** Told of each value chosen (a canvas entry that shows the app the setting is for). */
  readonly onValueChange?: (id: string, value: SettingValue) => void;
  readonly testID?: string;
}

//
// Style.
//

// The content panel's size where the page cross-fades: what the window keeps of its width beside
// the sidebar, and of its height under the header.
const PageBox = tiwi.view`
  flex
  flex-col
`;

// What takes the keys typed with nothing clicked: everything but the search field.
const Keys = tiwi.view`
  flex
  flex-col
  grow
  min-h-0
  min-w-0
`;

// The page, with the area's tabs over its top: it scrolls under them.
const Page = tiwi.view`
  relative
  flex
  flex-col
  grow
  min-h-0
  w-full
  overflow-hidden
`;

// The page fades out at its bottom edge where there is more to scroll, and not at its end.
const PageScroll = tiwi.scroll`
  grow
  min-h-0
  w-full
  scroll-fade-e-10
  scroll-fade-min-e-0
  bounce-always-y

  ${{
    // The scroll bar starts under the tabs, as the content does at rest.
    under: "scroll-bar-inset-t-11",
  }}
`;

// The room the tabs take over the top of the page: what is under them at rest is nothing.
const TabsRoom = tiwi.view`
  h-11
  shrink-0
`;

const HomeSearch = tiwi.view`
  shrink-0
  w-full
  max-w-[620px]
  self-center
  px-6
  pt-5
  pb-2
`;

//
// Component.
//

const KEYMAP = defineShortcuts([Back, Forward], {
  "go.back": STANDARD_SHORTCUTS["go.back"],
  "go.forward": STANDARD_SHORTCUTS["go.forward"],
}, {
  "go.back": STANDARD_ALTERNATES["go.back"],
  "go.forward": STANDARD_ALTERNATES["go.forward"],
});

const KEYS = ["*", "Backspace", "Escape", "Enter"];

// A swipe back or forward over the page, as T973's arrow look has it: its values and the arrow's size
// are that entry's.
const SWIPE: SwipeValues = { distance: 120, quickDistance: 40, quickSpeed: 600 };
const SWIPE_ARROW = 28;
const PANE_EDGE = 10;
const PANE_TOP = 54;

// The sidebar's widths, as Files has them.
const SIDEBAR_WIDTH = 200, MIN_SIDEBAR_WIDTH = 160, MAX_SIDEBAR_WIDTH = 320;

export const Settings: FC<SettingsProps> = props => {
  const { structure: asked, layout: layoutAsked, initialPlace, initialQuery = "", initialMark, initialValues, initialScroll, isPageCrossFaded, width = 980, height = 680, isAppWindow, onValueChange, testID = "settings" } = props;
  const structure = typeof asked === "string" ? STRUCTURES[asked] : asked;
  const layout = layoutAsked ?? structure.layout;
  // Without a battery (a desktop), the battery's room is named for what is left in it: power. Only
  // "no battery" does this: a battery that cannot be read just now keeps its room and its name.
  const system = useSystem();
  const battery = useBatteryStatus();
  const hasBattery = battery.status !== "noBattery";
  const screens = useScreens();
  const named = (a: Area): Area => {
    const as = { ...a, ...(hasBattery ? undefined : a.withoutBattery) };
    return { ...as, blocks: as.blocks.filter((b) => b.show === "link" || hasShown(thingOf(b.thing), battery, system)) };
  };
  const areas = areasOf(structure).map(named);
  const isHome = structure.nav === "home";
  const { values, setValue: keepValue } = useSettingValues(initialValues);
  const setValue = (id: string, value: SettingValue) => {
    keepValue(id, value);
    onValueChange?.(id, value);
  };
  // A page opened directly (a canvas entry) has the page that holds it behind it: the app's list,
  // the area, home.
  const [start] = useState((): readonly Place[] => {
    const at = initialPlace ?? { area: isHome ? undefined : areas[0]!.id };
    const holder = areas.find((a) => a.id === at.area);
    if (at.app != null) {
      return [{ area: at.area, thing: at.thing }, at];
    }
    if (at.agent != null) {
      return [{ area: at.area }, at];
    }
    if (at.storage != null) {
      return [{ area: at.area }, at];
    }
    if (at.screen != null || (at.thing != null && (layout === "rows" || holder == null || tabHolding(holder, at.thing) == null))) {
      return [{ area: at.area }, at];
    }
    return isHome && at.area != null ? [{ area: undefined }, at] : [at];
  });
  const pages = usePagePlace(start);
  const { place } = pages;
  const registry = useCommandRegistry(KEYMAP);
  const [query, setQuery] = useState(initialQuery);
  const [mark, setMark] = useState<string | undefined>(initialMark);
  const keysRef = useRef<HostNode>(null);
  const overviewOffset = useRef(0);
  const [keptOffset, setKeptOffset] = useState(0);
  const [sidebarWidth, setSidebarWidth] = useState(SIDEBAR_WIDTH);

  const hits = useMemo(() => searchSettings(query).filter((h) => isShown(h.placed.setting, battery, system) && homeOf(structure, h.placed.setting.id) != null), [query, structure, battery, system]);
  const places = useMemo(() => searchThings(query).map((t) => ({
    ...t,
    title: t.id === "battery" && !hasBattery ? strings.noBattery : t.title,
    // Storage's own figure is on its page; the card's older one is not repeated here (T802).
    summary: t.id === "storage" ? undefined : summaryOf(t, battery, system),
  })), [query, battery, system, hasBattery]);
  const isSearching = query.trim() !== "";

  // The keys go to the window's content from the start, so that typing needs no click first.
  useEffect(() => {
    if (keysRef.current) {
      native.focus(keysRef.current);
    }
  }, []);

  const area: Area | undefined = areas.find((a) => a.id === place.area);
  // An area of several parts shows one at a time, unless it is one page: the one chosen, or the
  // first (as rows, none until one is gone into).
  const isSplit = (a: Area) => layout !== "page" && tabsOf(a).length > 1;
  const parts = area != null && isSplit(area) ? tabsOf(area) : [];
  const tab = area != null && place.thing != null ? tabHolding(area, place.thing) : undefined;
  const part = parts.find((b) => b.thing === tab) ?? (place.thing == null && layout !== "rows" ? parts[0] : undefined);
  // One of several screens, gone into from the list of them.
  const screenIn = area?.id === "screen" && place.app == null && screens.screens.length > 1 ? screens.screens.find((s) => s.id === place.screen) : undefined;

  // From a search, Back leaves the results first.
  const back = () => {
    setMark(undefined);
    if (isSearching) {
      setQuery("");
    } else {
      pages.back();
    }
  };
  const forward = () => {
    setMark(undefined);
    setQuery("");
    pages.forward();
  };

  // Where a setting is in this structure, in the words a person sees there: the area, then its tab
  // (or its row), or the thing's name when it is a step further in.
  const whereOf = (id: string) => {
    const at = homeOf(structure, id);
    const { thing } = placedOf(id);
    if (!at) {
      return thing.title;
    }
    // An app's own setting is on that app's page.
    const app = system.apps.find((a) => a.id === placedOf(id).setting.app);
    if (app != null) {
      return `${at.area.title} › ${app.name}`;
    }
    const holder = areas.find((a) => a.id === at.area.id) ?? at.area;
    const block = partsOf(holder).find((b) => b.thing === thing.id);
    if (block != null && layout !== "page" && !isSplit(holder)) {
      return holder.title;
    }
    const inside = block != null && isSplit(holder) && !block.isUnder ? tabOf(block) : thing.title;
    return inside === holder.title ? holder.title : `${holder.title} › ${inside}`;
  };

  const open = (id: string) => {
    const at = homeOf(structure, id);
    const { setting, thing, group } = placedOf(id);
    if (!at) {
      return;
    }
    const holder = areas.find((a) => a.id === at.area.id) ?? at.area;
    const block = holder.blocks.find((b) => b.thing === thing.id);
    const isFurther = block?.show === "link" || isSplit(holder) || (layout === "page" && block?.show === "essentials" && group >= thing.essentials);
    setQuery("");
    setMark(id);
    if (setting.isDeeper) {
      pages.show({ area: at.area.id, thing: "apps", app: setting.app ?? "calls" });
    } else {
      pages.show({ area: at.area.id, thing: isFurther ? thing.id : undefined });
    }
  };

  const openThing = (id: string) => {
    const holder = areas.find((a) => a.blocks.some((b) => b.thing === id && b.show !== "link")) ?? areas.find((a) => a.blocks.some((b) => b.thing === id));
    setQuery("");
    setMark(undefined);
    const isWholeThere = holder != null && !isSplit(holder) && holder.blocks.some((b) => b.thing === id && b.show === "full");
    pages.show({ area: holder?.id ?? place.area, thing: isWholeThere ? undefined : (id as ThingId) });
  };

  const openArea = (id: string) => {
    setKeptOffset(0);
    setQuery("");
    setMark(undefined);
    pages.show({ area: id });
  };

  const onKey = (e: KeyDownEvent) => {
    if (e.key === "Escape") {
      setQuery("");
    } else if (e.key === "Backspace") {
      setQuery((q) => q.slice(0, -1));
    } else if (e.key === "Enter") {
      if (hits[0]) {
        open(hits[0].placed.setting.id);
      }
    } else if (e.key.length === 1 && !e.cmd && !e.ctrl) {
      setQuery((q) => q + e.key);
    }
  };

  // A sideways swipe over the page goes the way the header's buttons go, through the same history, and
  // does nothing where there is no page to go to (owner, 2026-12-31: "Content should also support back
  // gestures, using the overlay mode."). The page stays still; an arrow comes in over it.
  const canSwipeBack = isSearching || pages.canGoBack;
  const canSwipeForward = pages.canGoForward;
  const { swipe, onSwipe } = useSwipe(SWIPE, (way, hasCounted) => {
    if (hasCounted) {
      (way < 0 ? back : forward)();
    }
  });
  const swipeTo = canSwipeBack && canSwipeForward ? "both" : canSwipeBack ? "back" : canSwipeForward ? "forward" : undefined;

  const tabOf = (b: Block) => b.tab ?? titleOf(b, battery);
  // Every page is drawn as an area: a part alone (the area's links are with the first), a thing
  // opened from another, the parts as rows, or the area as it is.
  const pageOf = (a: Area): Area => {
    if (part != null) {
      const links = part === parts[0] ? a.blocks.filter((b) => b.show === "link") : [];
      const blocks = pagePartsOf(a, part.thing).map((b) => ({ ...b, show: "full" as const }));
      return { ...a, id: part.thing, title: layout === "tabs" ? a.title : titleOf(part, battery), blocks: [...blocks, ...links] };
    }
    if (place.thing != null) {
      const { id, title, icon, hue } = thingOf(place.thing);
      return { id, title, icon, hue, blocks: [{ thing: id, show: "full" }] };
    }
    return parts.length > 0 ? { ...a, blocks: a.blocks.filter((b) => !b.isUnder).map((b) => ({ ...b, show: "link" })) } : a;
  };
  const page = area != null ? pageOf(area) : undefined;
  const showScreen = (screen: string) => {
    setMark(undefined);
    pages.show({ area: place.area, thing: place.thing, screen });
  };
  // Going from one part to another is no step to come back from.
  const showPart = (thing: ThingId) => {
    setKeptOffset(0);
    setMark(undefined);
    pages.swap({ area: place.area, thing });
  };

  // Storage's overview, and what is gone into from it. Back to the overview finds it where it was left.
  const { report } = useStorage();
  const isStorage = !isSearching && (place.storage != null || (area?.id === "storage" && part?.thing === "storage" && place.app == null && place.agent == null));

  const agent = place.agent == null ? undefined : system.agentAccounts.find((a) => a.id === place.agent);
  const title = isSearching ? strings.search : place.storage != null ? storageTitle(place.storage, report) : place.app != null ? (system.apps.find((a) => a.id === place.app)?.name ?? strings.appName) : agent != null ? `${agent.program}, ${agent.name}` : (screenIn?.name ?? page?.title ?? strings.appName);
  const search = (
    <SearchField value={query} placeholder={strings.searchPlaceholder} label={strings.search} size={isHome ? "large" : undefined} variant={isHome ? "base" : "light"} testID={`${testID}-search`}
      onChange={(q) => { setQuery(q); setMark(undefined); }} onSubmit={() => { if (hits[0]) { open(hits[0].placed.setting.id); } }} />
  );

  const content = isSearching ? (
    <SearchResults query={query} hits={hits} places={places} whereOf={whereOf} values={values} testID={`${testID}-results`}
      onOpen={open} onOpenThing={openThing} onChange={setValue} />
  ) : place.app != null ? (
    <AppPage appId={place.app} values={values} markedId={mark} testID={`${testID}-app`} onChange={setValue} />
  ) : agent != null ? (
    <AgentPage accountId={agent.id} values={values} testID={`${testID}-agent`} onChange={setValue} />
  ) : isStorage ? (
    <StorageRoom page={place.storage ?? { kind: "overview" }} testID={`${testID}-page`} onOpen={(next) => {
      setMark(undefined);
      setKeptOffset(overviewOffset.current);
      pages.show({ area: place.area, thing: "storage", storage: next });
    }} />
  ) : page != null ? (
    <RoomPage key={place.screen ?? page.id} area={page} values={values} markedId={mark} testID={`${testID}-page`} onChange={setValue}
      onOpenThing={(id) => { setMark(undefined); pages.show({ area: place.area, thing: id as ThingId }); }} onOpenApp={(id) => { setMark(undefined); pages.show({ ...place, app: id }); }} />
  ) : (
    <HomePage structure={structure} values={values} testID={`${testID}-home`} onChange={setValue} onOpenArea={(id) => pages.show({ area: id })} />
  );

  const hasTabs = layout === "tabs" && part != null && place.app == null && place.agent == null && place.storage == null && !isSearching;
  // Each page starts at its top: its own scroller, and nothing is under the tabs until it is scrolled.
  // `initialScroll` is for the page the window opens on, the first time only (a canvas entry's). Given to
  // every page's scroller, it opened each page scrolled (owner, 2026-12-31: "When I open settings pages
  // they scroll the content to the bottom.").
  const pageKey = `${isSearching ? "search" : ""}/${place.area}/${part?.thing ?? place.thing}/${place.app}/${place.agent}/${place.screen}/${JSON.stringify(place.storage)}`;
  const isStorageOverview = isStorage && place.storage == null;
  const [scrolled, setScrolled] = useState(() => (initialScroll == null ? undefined : pageKey));
  const [openedKey, setOpenedKey] = useState<string | undefined>(pageKey);
  if (openedKey !== undefined && openedKey !== pageKey) {
    setOpenedKey(undefined);
  }
  const tabs = hasTabs ? (
    <PinnedTabs isUnder={scrolled === pageKey} testID={`${testID}-pinned`}>
      <SegmentedControl isCrossFading label={strings.parts(area?.title ?? "")} options={parts.map((b) => ({ value: b.thing, label: tabOf(b) }))} value={part.thing} testID={`${testID}-tabs`} onChange={showPart} />
    </PinnedTabs>
  ) : null;

  const scroller = (
    <PageScroll key={pageKey} role="none" $under={hasTabs} testID={`${testID}-scroll`} initialScroll={initialScroll != null && openedKey === pageKey ? { offset: initialScroll } : isStorageOverview && keptOffset > 0 ? { offset: keptOffset } : undefined}
      onScroll={({ y }) => {
        if (isStorageOverview) {
          overviewOffset.current = y;
        }
        setScrolled(y > 0 ? pageKey : undefined);
      }}>
      {hasTabs ? <TabsRoom role="none" /> : null}
      {content}
    </PageScroll>
  );

  const scrolling = (
    <Page role="none" onSwipe={swipeTo ? onSwipe : undefined} testID={`${testID}-swipes`}>
      <Keys ref={isHome ? keysRef : undefined} role="none" focusable keys={KEYS} onKeyDown={onKey}>
        {isPageCrossFaded ? (
          <CrossFade contentKey={pageKey} resize="instant">
            <PageBox role="none" style={{ w: width - sidebarWidth - PANE_EDGE, h: height - PANE_TOP }}>{scroller}</PageBox>
          </CrossFade>
        ) : scroller}
      </Keys>
      {tabs}
      <SwipeArrow way={-1} swipe={swipe} distance={SWIPE.distance} size={SWIPE_ARROW} />
      <SwipeArrow way={1} swipe={swipe} distance={SWIPE.distance} size={SWIPE_ARROW} />
    </Page>
  );

  // The library's sidebar, as Files has it: the areas, and with the parts in the sidebar, the open
  // area's parts under it.
  const sections: SidebarSection[] = structure.groups.map((group, gi) => ({
    id: `group-${gi}`,
    isApart: gi > 0,
    items: group.areas.map((a) => ({
      id: a.id,
      label: named(a).title,
      icon: a.icon,
      tile: a.hue,
      // The person's own account has their initials where the tile is.
      initials: a.isOwnAccount ? system.userInitials : undefined,
      children: layout === "sidebar" && !isSearching && a.id === place.area ? parts.map((b) => ({ id: `part:${b.thing}`, label: tabOf(b) })) : undefined,
    })),
  }));
  const selected = isSearching ? null : layout === "sidebar" && part != null ? `part:${part.thing}` : place.area ?? null;

  // What a section's row has left for a picture: the window without its sidebar, a page of 620 points at
  // most, its margins and the row's own.
  const rowWidth = Math.min(620, width - (isHome ? 16 : sidebarWidth + 8)) - 72;

  return (
    <CommandWindow registry={registry}>
    <PageCommands canGoBack={isSearching || pages.canGoBack} canGoForward={pages.canGoForward} onBack={back} onForward={forward} />
    <ScreensContext.Provider value={screens}>
    <ScreenViewContext.Provider value={{ shownId: place.screen, onShow: showScreen }}>
    <AgentViewContext.Provider value={(id) => { setMark(undefined); pages.show({ area: place.area, agent: id }); }}>
    <RowWidthContext.Provider value={rowWidth}>
    <WindowFrame title={strings.appName} isAppWindow={isAppWindow} width={width} height={height} layout="unified" testID={testID} header={
      <WindowHeader title={title} startButtons={<NavigationButtons testID={`${testID}-nav`} />} search={isHome ? undefined : search} testID={`${testID}-header`} />
    }>
      {isHome ? (
        <WindowContent isAlone testID={`${testID}-content`}>
          {place.area == null || isSearching ? <HomeSearch role="none">{search}</HomeSearch> : null}
          {scrolling}
        </WindowContent>
      ) : (
        <SplitView testID={`${testID}-split`} onResize={(_, next) => setSidebarWidth(next)} panes={[
          {
            id: "sidebar",
            label: strings.areas,
            width: sidebarWidth,
            minWidth: MIN_SIDEBAR_WIDTH,
            maxWidth: MAX_SIDEBAR_WIDTH,
            isSidebar: true,
            content: (
              <Keys ref={keysRef} role="none" focusable keys={KEYS} onKeyDown={onKey}>
                <Sidebar label={strings.areas} sections={sections} selected={selected} expanded={place.area == null ? [] : [place.area]}
                  testID={`${testID}-area`} onSelect={(id) => (id.startsWith("part:") ? showPart(id.slice(5) as ThingId) : openArea(id))} />
              </Keys>
            ),
          },
          { id: "content", label: title, minWidth: 480, content: scrolling },
        ]} />
      )}
    </WindowFrame>
    </RowWidthContext.Provider>
    </AgentViewContext.Provider>
    </ScreenViewContext.Provider>
    </ScreensContext.Provider>
    </CommandWindow>
  );
};
