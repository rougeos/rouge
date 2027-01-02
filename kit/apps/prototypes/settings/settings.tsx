// The Settings prototype (T372): one window that draws any of the candidate organizations
// (structures.ts) over the same settings (catalog.ts). With a sidebar: the areas in it, the chosen
// area's page at the right, and the search field at the top of the window, at the right. With a home
// page: the search field over a page of what is used every day, what needs a look and every area as
// a tile; an area is gone into, and Back comes home.
//
// Search is the first way in: typing anywhere in the window, with nothing clicked, goes into the
// search field, and every key shows the results at once (search.ts), where the page was. The arrows
// move between results and Return opens the marked one: its page, with the setting marked, in view
// and holding the keyboard. Escape clears the search and gives the page back where it was.
//
// What is fake: every value starts from the catalog and lives in memory; the system's state is
// a made-up laptop (useSystem.ts); rows that go to a page not drawn yet (a network's details,
// keyboard shortcuts, learned words) do nothing; nothing is applied to the system.
import { useEffect, useMemo, useRef, useState, type FC } from "react";
import { instantly, native, useIsMotionReduced, type HostNode, type KeyDownEvent, type ScrollPlace } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { Back, CommandWindow, defineShortcuts, Forward, STANDARD_ALTERNATES, STANDARD_SHORTCUTS, useCommandRegistry } from "@rouge-kit/commands";
import { PageCommands } from "./pageCommands.tsx";
import { usePagePlace, type Place } from "./usePagePlace.ts";
import { NavigationButtons, SearchField, SegmentedControl, Sidebar, SplitView, WindowContent, WindowFrame, WindowHeader, type SidebarSection } from "@rouge-kit/components";
import { placedOf, thingOf, type ThingId } from "./catalog.ts";
import { indexOf, search as searchIn, type SearchHit, type Target } from "./search.ts";
import { areasOf, pagePartsOf, partsOf, STRUCTURES, tabHolding, tabsOf, type Area, type Block, type PageLayout, type Structure, type StructureId } from "./structures.ts";
import { homeOf } from "./test-list.ts";
import { useSettingValues, type SettingValue } from "./useSettingValues.ts";
import { hasShown, isShown, titleOf } from "./shown.ts";
import { useBatteryStatus } from "./useBatteryStatus.ts";
import { RowWidthContext } from "./useRowWidth.ts";
import { ScreensContext, useScreens } from "./useScreens.ts";
import { useSystem } from "./useSystem.ts";
import { AppPage } from "./appPage.tsx";
import { AgentPage } from "./agentPage.tsx";
import { AgentViewContext } from "./agent-view.ts";
import { HomePage } from "./homePage.tsx";
import { CoverPages } from "./coverPages.tsx";
import { SettingsPage } from "./settingsPage.tsx";
import { SwipeArrow } from "../back-swipe/swipeArrow.tsx";
import { useSwipe, type SwipeValues } from "../back-swipe/useSwipe.ts";
import { RoomPage } from "./roomPage.tsx";
import { ScreenViewContext } from "./screen-view.ts";
import { SearchResults, type ResultPress } from "./searchResults.tsx";
import { strings } from "./strings.ts";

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
  /** A history to start in, and which of it is shown (an entry that swipes both ways at once). */
  readonly initialPlaces?: readonly Place[];
  readonly initialAt?: number;
  readonly swipeLook?: "arrow" | "cover";
  readonly initialSidebarWidth?: number;
  readonly initialQuery?: string;
  readonly initialMark?: string;
  /** What pressing a search result does (AREAS.md, "Search"). */
  readonly resultPress?: ResultPress;
  /** Where the page is scrolled to when the window opens, in points (a canvas entry's). */
  readonly initialScroll?: number;
  /** Values that differ from the catalog's at the start (the chart's range, a chosen hour). */
  readonly initialValues?: Readonly<Record<string, SettingValue>>;
  readonly width?: number;
  readonly height?: number;
  readonly isAppWindow?: boolean;
  readonly testID?: string;
}

//
// Style.
//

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

const FieldKeys = tiwi.view`
  flex
  flex-row
  items-center
`;

const HomeSearch = tiwi.view`
  shrink-0
  w-full
  max-w-[620px]
  self-center
  px-6
  pt-page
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

// While results are shown the arrows move between them, in the search field too; at other times they
// stay the page's, to scroll it.
const FIELD_KEYS = ["ArrowUp", "ArrowDown"];
const SEARCH_KEYS = [...KEYS, ...FIELD_KEYS];

// What a swipe back or forward looks like: the arrow, or the cover navigation (coverPages.tsx), which
// is here to be judged beside it.
const SWIPE_LOOK: "arrow" | "cover" = "arrow";

// How long the cover navigation's pages take to rest (motion-move, at rest at 1.5 times its 0.4 s).
const RESTS_MS = 650;

// The card's margins at the window's sides.
const CARD_EDGE = 8;

// A swipe back or forward over the page, as T973's arrow look has it: its values and the arrow's size
// are that entry's.
const SWIPE: SwipeValues = { distance: 120, quickDistance: 40, quickSpeed: 600 };
const SWIPE_ARROW = 28;

// The sidebar's widths, as Files has them.
const SIDEBAR_WIDTH = 200, MIN_SIDEBAR_WIDTH = 160, MAX_SIDEBAR_WIDTH = 320;

export const Settings: FC<SettingsProps> = props => {
  const { structure: asked, layout: layoutAsked, initialPlace, initialQuery = "", initialMark, resultPress = "changes", initialValues, initialScroll, initialPlaces, initialAt, swipeLook = SWIPE_LOOK, initialSidebarWidth = SIDEBAR_WIDTH, width = 980, height = 680, isAppWindow, testID = "settings" } = props;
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
  const { values, setValue } = useSettingValues(initialValues);
  // A page opened directly (a canvas entry) has the page that holds it behind it: the app's list,
  // the area, home.
  const [start] = useState((): readonly Place[] => {
    if (initialPlaces !== undefined) {
      return initialPlaces;
    }
    const at = initialPlace ?? { area: isHome ? undefined : areas[0]!.id };
    const holder = areas.find((a) => a.id === at.area);
    if (at.app != null) {
      return [{ area: at.area, thing: at.thing }, at];
    }
    if (at.agent != null) {
      return [{ area: at.area }, at];
    }
    if (at.screen != null || (at.thing != null && (layout === "rows" || holder == null || tabHolding(holder, at.thing) == null))) {
      return [{ area: at.area }, at];
    }
    return isHome && at.area != null ? [{ area: undefined }, at] : [at];
  });
  const pages = usePagePlace(start, initialAt);
  const { place } = pages;
  const registry = useCommandRegistry(KEYMAP);
  const [query, setQuery] = useState(initialQuery);
  const [mark, setMark] = useState<string | undefined>(initialMark);
  const keysRef = useRef<HostNode>(null);
  const [sidebarWidth, setSidebarWidth] = useState(initialSidebarWidth);

  const index = useMemo(() => indexOf({
    areas: areasOf(structure).map(named),
    devices: system.devices,
    printers: system.printers,
    apps: system.apps,
    isOffered: (id) => isShown(placedOf(id).setting, battery, system),
  }), [structure, battery, system]);
  const hits = useMemo(() => searchIn(index, query), [index, query]);
  // The marked result: the first, until the arrows move it; another query starts over.
  const [walked, setWalked] = useState<{ readonly query: string; readonly at: number }>();
  const chosen = walked?.query === query ? Math.min(walked.at, Math.max(0, hits.length - 1)) : 0;
  const isSearching = query.trim() !== "";

  // The keys go to the window's content from the start, so that typing needs no click first.
  useEffect(() => {
    if (keysRef.current) {
      native.focus(keysRef.current);
    }
  }, []);

  // An area of several parts shows one at a time, unless it is one page: the one chosen, or the
  // first (as rows, none until one is gone into).
  const isSplit = (a: Area) => layout !== "page" && tabsOf(a).length > 1;

  // Leaving a search without opening a result gives the page back where it was.
  const [returnKey, setReturnKey] = useState<string>();
  const type = (to: string) => {
    if (isSearching && to.trim() === "") {
      setReturnKey(pageKey.replace(/^search/, ""));
    }
    setQuery(to);
    setMark(undefined);
  };

  // From a search, Back leaves the results first.
  const back = () => {
    setMark(undefined);
    if (isSearching) {
      type("");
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
      pages.show({ area: at.area.id, thing: "apps", app: "calls" });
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
    setUnder(undefined);
    setQuery("");
    setMark(undefined);
    pages.show({ area: id });
  };

  const openTarget = (target: Target) => {
    switch (target.kind) {
      case "setting":
        open(target.id);
        break;
      case "device":
        open(target.setting);
        break;
      case "area":
        openArea(target.id);
        break;
      case "thing":
        openThing(target.id);
        break;
      case "app":
            setQuery("");
        setMark(undefined);
        pages.show({ area: homeOf(structure, "apps.list")?.area.id, thing: "apps", app: target.id });
        break;
    }
  };
  const openSelected = () => {
    const hit = hits[chosen];
    if (hit) {
      openTarget(hit.found.target);
    }
  };

  // What a result says under its name: where it lives; an area's page, what is in it.
  const placeWords = (hit: SearchHit) => {
    const { target } = hit.found;
    switch (target.kind) {
      case "setting": {
        // Two of one name in one place (Sleep After on battery and plugged in) say their group too.
        const where = whereOf(target.id);
        const { group, thing } = placedOf(target.id);
        const isTwin = hits.some((other) => other.found.target.kind === "setting" && other.found.target.id !== target.id && other.found.title === hit.found.title && whereOf(other.found.target.id) === where);
        const heading = thing.groups[group]!.title;
        return isTwin && heading != null ? `${where} › ${heading}` : where;
      }
      case "device":
        return whereOf(target.setting);
      case "app":
        return whereOf("apps.list");
      case "area": {
        const area = areas.find((a) => a.id === target.id)!;
        return area.line ?? area.title;
      }
      case "thing":
        return areas.find((a) => a.blocks.some((b) => b.thing === target.id && b.show !== "link"))?.title ?? strings.appName;
    }
  };

  const keys = isSearching ? SEARCH_KEYS : KEYS;
  const onKey = (e: KeyDownEvent) => {
    if (e.key === "Escape") {
      type("");
    } else if (e.key === "Backspace") {
      type(query.slice(0, -1));
    } else if (e.key === "Enter") {
      openSelected();
    } else if (e.key === "ArrowUp" || e.key === "ArrowDown") {
      if (hits.length > 0) {
        setWalked({ query, at: Math.max(0, Math.min(hits.length - 1, chosen + (e.key === "ArrowUp" ? -1 : 1))) });
      }
    } else if (e.key.length === 1 && !e.cmd && !e.ctrl) {
      // A search begun from the sidebar's list takes the keys from it, so that the arrows move
      // between the results and not between the areas.
      if (!isSearching && keysRef.current) {
        native.focus(keysRef.current);
      }
      type(query + e.key);
    }
  };

  const tabOf = (b: Block) => b.tab ?? titleOf(b, battery);
  const showScreen = (screen: string) => {
    setMark(undefined);
    pages.show({ area: place.area, thing: place.thing, screen });
  };
  // Going from one part to another is no step to come back from.
  const showPart = (thing: ThingId) => {
    setMark(undefined);
    pages.swap({ area: place.area, thing });
  };
  const search = (
    <SearchField value={query} placeholder={strings.searchPlaceholder} label={strings.search} size={isHome ? "large" : undefined} variant={isHome ? "base" : "light"} testID={`${testID}-search`}
      onChange={type} onSubmit={openSelected} />
  );
  const searchField = <FieldKeys role="none" keys={FIELD_KEYS} onKeyDown={onKey}>{search}</FieldKeys>;

  // The page of a place: the one shown, or one under it in the history, which has no search results
  // and no mark.
  const viewOf = (at: Place, isFront: boolean) => {
    const id = isFront ? testID : `${testID}-under`;
    const isResults = isFront && isSearching;
    const markedId = isFront ? mark : undefined;
    const area: Area | undefined = areas.find((a) => a.id === at.area);
    const parts = area != null && isSplit(area) ? tabsOf(area) : [];
    const tab = area != null && at.thing != null ? tabHolding(area, at.thing) : undefined;
    const part = parts.find((b) => b.thing === tab) ?? (at.thing == null && layout !== "rows" ? parts[0] : undefined);
    // One of several screens, gone into from the list of them.
    const screenIn = area?.id === "screen" && at.app == null && screens.screens.length > 1 ? screens.screens.find((s) => s.id === at.screen) : undefined;
    // Every page is drawn as an area: a part alone (the area's links are with the first), a thing
    // opened from another, the parts as rows, or the area as it is.
    const pageOf = (a: Area): Area => {
      if (part != null) {
        const links = part === parts[0] ? a.blocks.filter((b) => b.show === "link") : [];
        const blocks = pagePartsOf(a, part.thing).map((b) => ({ ...b, show: "full" as const }));
        return { ...a, id: part.thing, title: layout === "tabs" ? a.title : titleOf(part, battery), blocks: [...blocks, ...links] };
      }
      if (at.thing != null) {
        const { id, title, icon, hue } = thingOf(at.thing);
        return { id, title, icon, hue, blocks: [{ thing: id, show: "full" }] };
      }
      return parts.length > 0 ? { ...a, blocks: a.blocks.filter((b) => !b.isUnder).map((b) => ({ ...b, show: "link" })) } : a;
    };
    const page = area != null ? pageOf(area) : undefined;
    const agent = at.agent == null ? undefined : system.agentAccounts.find((a) => a.id === at.agent);
    const title = isResults ? strings.search : at.app != null ? (system.apps.find((a) => a.id === at.app)?.name ?? strings.appName) : agent != null ? `${agent.program}, ${agent.name}` : (screenIn?.name ?? page?.title ?? strings.appName);

    const content = isResults ? (
      <SearchResults query={query} hits={hits} selected={chosen} isWalking={walked?.query === query} press={resultPress} whereOf={placeWords} values={values} testID={`${id}-results`}
        onOpen={openTarget} onChange={setValue} />
    ) : at.app != null ? (
      <AppPage appId={at.app} values={values} markedId={markedId} testID={`${id}-app`} onChange={setValue} />
    ) : agent != null ? (
      <AgentPage accountId={agent.id} values={values} testID={`${id}-agent`} onChange={setValue} />
    ) : page != null ? (
      <RoomPage key={at.screen ?? page.id} area={page} values={values} markedId={markedId} testID={`${id}-page`} onChange={setValue}
        onOpenThing={(thing) => { setMark(undefined); pages.show({ area: at.area, thing: thing as ThingId }); }} onOpenApp={(app) => { setMark(undefined); pages.show({ ...at, app }); }} />
    ) : (
      <HomePage structure={structure} values={values} testID={`${id}-home`} onChange={setValue} onOpenArea={(to) => pages.show({ area: to })} />
    );

    const hasTabs = layout === "tabs" && part != null && at.app == null && at.agent == null && !isResults;
    const tabs = hasTabs ? (
      <SegmentedControl isCrossFading label={strings.parts(area?.title ?? "")} options={parts.map((b) => ({ value: b.thing, label: tabOf(b) }))} value={part.thing} testID={`${id}-tabs`} onChange={showPart} />
    ) : undefined;
    const pageKey = `${isResults ? "search" : ""}/${at.area}/${part?.thing ?? at.thing}/${at.app}/${at.agent}/${at.screen}`;

    return { id, parts, part, title, content, tabs, pageKey };
  };
  const front = viewOf(place, true);
  const { parts, part, title, pageKey } = front;

  // Each page starts at its top: its own scroller. `initialScroll` is for the page the window opens
  // on, the first time only (a canvas entry's). Given to every page's scroller, it opened each page
  // scrolled (owner, 2026-12-31: "When I open settings pages they scroll the content to the bottom.").
  // The cover navigation keeps where each page was left, which is what the page under another shows.
  const [openedKey, setOpenedKey] = useState<string | undefined>(pageKey);
  if (openedKey !== undefined && openedKey !== pageKey) {
    setOpenedKey(undefined);
  }
  const leftAt = useRef(new Map<string, number>());
  // Only the page a search was left on comes back scrolled; any other move forgets it.
  if (returnKey !== undefined && !isSearching && returnKey !== pageKey) {
    setReturnKey(undefined);
  }

  // The cover navigation (no home page in it): the pages are told apart by a number that a swipe
  // carries with the page, and that anything else leaves as it is, so that it cross-fades there.
  const isCover = swipeLook === "cover" && !isHome;
  const isMotionReduced = useIsMotionReduced();
  const [shownId, setShownId] = useState(0);
  // The other page of the swipe that just ended, drawn until both are at rest.
  const [under, setUnder] = useState<{ readonly id: number; readonly index: number }>();
  useEffect(() => {
    if (under === undefined) {
      return undefined;
    }
    const timer = setTimeout(() => instantly(() => setUnder(undefined)), RESTS_MS);
    return () => clearTimeout(timer);
  }, [under]);
  const otherAt = (index: number) => ({ id: under?.index === index ? under.id : Math.max(shownId, under?.id ?? 0) + 1, index });

  // A sideways swipe over the page goes the way the header's buttons go, through the same history, and
  // does nothing where there is no page to go to (owner, 2026-12-31: "Content should also support back
  // gestures, using the overlay mode.").
  const canSwipeBack = isSearching || pages.canGoBack;
  const canSwipeForward = pages.canGoForward;
  const { swipe, onSwipe } = useSwipe(SWIPE, (way, hasCounted) => {
    if (isCover && !isSearching) {
      const other = otherAt(pages.at + way);
      if (hasCounted) {
        setShownId(other.id);
      }
      setUnder(isMotionReduced ? undefined : hasCounted ? { id: shownId, index: pages.at } : other);
    }
    if (hasCounted) {
      (way < 0 ? back : forward)();
    }
  });
  const swipeTo = canSwipeBack && canSwipeForward ? "both" : canSwipeBack ? "back" : canSwipeForward ? "forward" : undefined;

  // A page with its tabs, as the window draws it: the one shown, or one of the cover navigation's.
  const pageAt = (view: ReturnType<typeof viewOf>, isFront: boolean) => (
    <SettingsPage pageKey={view.pageKey} tabs={view.tabs} testID={view.id} keysRef={isFront && isHome ? keysRef : undefined} keys={keys} onKeyDown={onKey}
      initialScroll={(isCover || (isFront && returnKey === view.pageKey) ? leftAt.current.get(view.pageKey) : undefined) ?? (initialScroll == null || openedKey !== view.pageKey ? undefined : initialScroll)}
      onScrolled={(y) => leftAt.current.set(view.pageKey, y)}>
      {view.content}
    </SettingsPage>
  );

  // The cover navigation's pages: the one shown, and during a swipe and its settling one more. With
  // Reduce Motion nothing follows the fingers, and the page changes at once at the lift.
  const cardWidth = width - sidebarWidth - CARD_EDGE;
  const isFollowed = isCover && !isMotionReduced && !isSearching && swipe.travel > 0;
  const other = isFollowed ? otherAt(pages.at + swipe.way) : under;
  const layers = !isCover ? [] : [{ id: shownId, index: pages.at }, ...(other !== undefined && other.index !== pages.at && pages.places[other.index] !== undefined ? [other] : [])];

  const scrolling = (
    <Page role="none" swipe={swipeTo} onSwipe={onSwipe} testID={`${testID}-swipes`}>
      {isCover ? (
        <CoverPages width={cardWidth} drawnAt={isFollowed ? pages.at + swipe.way * Math.min(1, swipe.travel / cardWidth) : pages.at} isMoving={isFollowed || under !== undefined} testID={`${testID}-cover`}
          layers={layers.map(({ id, index }) => {
            const isFront = index === pages.at;
            const at = pages.places[index]!;
            return { id, index, page: (
              <ScreenViewContext.Provider value={{ shownId: at.screen, onShow: showScreen }}>{pageAt(isFront ? front : viewOf(at, false), isFront)}</ScreenViewContext.Provider>
            ) };
          })} />
      ) : (
        <>
          {pageAt(front, true)}
          <SwipeArrow way={-1} swipe={swipe} distance={SWIPE.distance} size={SWIPE_ARROW} />
          <SwipeArrow way={1} swipe={swipe} distance={SWIPE.distance} size={SWIPE_ARROW} />
        </>
      )}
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
    <PageCommands canGoBack={isSearching || pages.canGoBack} canGoForward={pages.canGoForward}
      onBack={() => { setUnder(undefined); back(); }} onForward={() => { setUnder(undefined); forward(); }} />
    <ScreensContext.Provider value={screens}>
    <ScreenViewContext.Provider value={{ shownId: place.screen, onShow: showScreen }}>
    <AgentViewContext.Provider value={(id) => { setMark(undefined); pages.show({ area: place.area, agent: id }); }}>
    <RowWidthContext.Provider value={rowWidth}>
    <WindowFrame title={strings.appName} isAppWindow={isAppWindow} width={width} height={height} layout="unified" testID={testID} header={
      <WindowHeader title={title} startButtons={<NavigationButtons testID={`${testID}-nav`} />} search={isHome ? undefined : searchField} testID={`${testID}-header`} />
    }>
      {isHome ? (
        <WindowContent isAlone testID={`${testID}-content`}>
          {place.area == null || isSearching ? <HomeSearch role="none">{searchField}</HomeSearch> : null}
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
              <Keys ref={keysRef} role="none" focusable keys={keys} onKeyDown={onKey}>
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
