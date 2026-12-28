// The Settings prototype (T372): one window that draws any of the candidate organizations
// (structures.ts) over the same settings (catalog.ts). With a sidebar: the search field at its
// top, the areas under it, the chosen area's page at the right. With a home page: the search
// field over a page of what is used every day, what needs a look and every area as a tile; an
// area is gone into, and Back comes home.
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
import { native, type HostNode, type KeyDownEvent } from "@rouge-kit/react";
import { tiwi } from "@rouge-kit/style";
import { chevronLeft } from "@rouge-kit/icons";
import { barMetrics, Row, IconButton, SearchField, SegmentedControl, Toolbar, ToolbarSpace, ToolbarTitle, TOOLBAR_INSET, useMetrics, WindowContent, WindowFrame } from "@rouge-kit/components";
import { placedOf, thingOf, type ThingId } from "./catalog.ts";
import { searchSettings, searchThings } from "./search.ts";
import { areasOf, contentsOf, partsOf, STRUCTURES, type Area, type Block, type PageLayout, type Structure, type StructureId } from "./structures.ts";
import { homeOf } from "./test-list.ts";
import { useSettingValues, type SettingValue } from "./useSettingValues.ts";
import { hasShown, isShown, summaryOf, titleOf } from "./shown.ts";
import { useBatteryStatus } from "./useBatteryStatus.ts";
import { RowWidthContext } from "./useRowWidth.ts";
import { ScreensContext, useScreens } from "./useScreens.ts";
import { useSystem } from "./useSystem.ts";
import { AppPage } from "./appPage.tsx";
import { AreaRow } from "./areaRow.tsx";
import { HomePage } from "./homePage.tsx";
import { PartRow } from "./partRow.tsx";
import { RoomPage } from "./roomPage.tsx";
import { ScreenViewContext, type ScreenLook } from "./screen-view.ts";
import { SearchResults } from "./searchResults.tsx";
import { strings } from "./strings.ts";

//
// Types.
//

interface Place {
  /** The area shown; none for the home page. */
  readonly area: string | undefined;
  /** The part of the area shown, or a thing opened from it, a step further in. */
  readonly thing?: ThingId;
  /** An app's page, opened from the list of apps. */
  readonly app?: string;
  /** The screen whose settings show, where there are several (screen-view.ts). */
  readonly screen?: string;
}

//
// Props.
//

export interface SettingsProps {
  /** One of the candidates, or the leading one with a choice made another way (structures.ts). */
  readonly structure: StructureId | Structure;
  /** The way the Screen page is laid out. */
  readonly screenLook?: ScreenLook;
  /** Pages say where else to look, by the other area's name. */
  readonly hasElsewhere?: boolean;
  /** How an area of several parts shows them; the structure's own way when left out. */
  readonly layout?: PageLayout;
  readonly initialPlace?: Place;
  readonly initialQuery?: string;
  readonly initialMark?: string;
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

const Body = tiwi.view`
  flex
  flex-row
  w-full
  h-full
  min-h-0
`;

const SidePane = tiwi.view`
  flex
  flex-col
  w-[236px]
  shrink-0
  h-full
  gap-1
`;

// Under the window's lights, as in Messages: the field starts at the side pane's top.
const SearchBox = tiwi.view`
  shrink-0
  px-2.5
  pt-0.5
  pb-2
`;

// What takes the keys typed with nothing clicked: everything but the search field.
const Keys = tiwi.view`
  flex
  flex-col
  grow
  min-h-0
  min-w-0
`;

const AreaScroll = tiwi.scroll`
  grow
  min-h-0
  pb-2
`;

// One area with its tabs, when they are in the sidebar: what is brought into view when it opens.
const AreaSpot = tiwi.view`
  flex
  flex-col
  gap-px
`;

const Group = tiwi.view`
  flex
  flex-col
  gap-px

  ${{
    spaced: "pt-3",
  }}
`;

// The content runs to the window's top, as in Messages (owner, T372: "Content should be full
// height, like the messages app."): the window keeps its bar for the lights, over the sidebar,
// and the content's column is drawn over the bar's place (a negative top margin of the bar's
// height, set in the component), so the card starts at the toolbar inset below the window's top.
const FullHeight = tiwi.view`
  flex
  flex-col
  grow
  min-w-0
  pt-2
`;

// The card's header, on the line of the window's lights: Back when there is a way back, then the
// page's name (the page itself no longer repeats it). Its height puts its centre on the lights'
// centre line (set in the component), the card's own surface, no line under it.
const Header = tiwi(Row)`
  items-center
  gap-1
  shrink-0
  w-full
  px-3
`;

const HeaderTitle = tiwi.text`
  text-xs
  font-semibold
  text-primary
  truncate
  min-w-0
  px-1
  inactive:text-secondary
`;

// The area's parts, one shown at a time: in the middle under the page's name, and still while the
// page scrolls, so that the way to the others is always in sight.
const Tabs = tiwi(Row)`
  justify-center
  shrink-0
  w-full
  px-6
  pt-2
  pb-3
`;

const PageScroll = tiwi.scroll`
  grow
  min-h-0
  w-full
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

const KEYS = ["*", "Backspace", "Escape", "Enter"];

export const Settings: FC<SettingsProps> = props => {
  const { structure: asked, screenLook = "page", hasElsewhere, layout: layoutAsked, initialPlace, initialQuery = "", initialMark, initialValues, width = 980, height = 680, isAppWindow, testID = "settings" } = props;
  const structure = typeof asked === "string" ? STRUCTURES[asked] : asked;
  const layout = layoutAsked ?? structure.layout;
  // Without a battery (a desktop), the battery's room is named for what is left in it: power. Only
  // "no battery" does this: a battery that cannot be read just now keeps its room and its name.
  const system = useSystem();
  const battery = useBatteryStatus();
  const hasBattery = battery.status !== "noBattery";
  const screens = useScreens();
  const named = (a: Area): Area => ({
    ...a, ...(hasBattery ? undefined : a.withoutBattery), blocks: a.blocks.filter((b) => b.show === "link" || hasShown(thingOf(b.thing), battery, system)),
  });
  const areas = areasOf(structure).map(named);
  const isHome = structure.nav === "home";
  const { values, setValue } = useSettingValues(initialValues);
  const [place, setPlace] = useState<Place>(initialPlace ?? { area: isHome ? undefined : areas[0]!.id });
  const [history, setHistory] = useState<readonly Place[]>([]);
  const [query, setQuery] = useState(initialQuery);
  const [mark, setMark] = useState<string | undefined>(initialMark);
  const keysRef = useRef<HostNode>(null);
  const areasRef = useRef<HostNode>(null);
  const openAreaRef = useRef<HostNode>(null);

  const hits = useMemo(() => searchSettings(query).filter((h) => isShown(h.placed.setting, battery, system)), [query, battery, system]);
  const places = useMemo(() => searchThings(query).map((t) => ({
    ...t,
    title: t.id === "battery" && !hasBattery ? strings.noBattery : t.title,
    summary: summaryOf(t, battery, system),
  })), [query, battery, system, hasBattery]);
  const isSearching = query.trim() !== "";

  // The keys go to the window's content from the start, so that typing needs no click first.
  // An area opened from somewhere else (search, another app, a small window) is brought into view.
  useEffect(() => {
    const show = async () => {
      if (!areasRef.current || !openAreaRef.current) return;
      const [list, row, at] = await Promise.all([native.rect(areasRef.current), native.rect(openAreaRef.current), native.scroll(areasRef.current)]);
      if (!list || !row || !at || !areasRef.current) return;
      const above = list[1] - row[1], below = row[1] + row[3] - (list[1] + list[3]);
      if (above > 0) native.scrollTo(areasRef.current, 0, Math.max(0, at[1] - above - 8));
      else if (below > 0) native.scrollTo(areasRef.current, 0, at[1] + below + 8);
    };
    void show();
  }, [place.area]);

  useEffect(() => {
    if (keysRef.current) {
      native.focus(keysRef.current);
    }
  }, []);

  const area: Area | undefined = areas.find((a) => a.id === place.area);
  // An area of several parts shows one at a time, unless it is one page: the one chosen, or the
  // first (as rows, none until one is gone into).
  const isSplit = (a: Area) => layout !== "page" && partsOf(a).length > 1;
  const parts = area != null && isSplit(area) ? partsOf(area) : [];
  const part = parts.find((b) => b.thing === place.thing) ?? (place.thing == null && layout !== "rows" ? parts[0] : undefined);
  // Several screens, each with its own page: under a tab, or gone into from the list of them.
  const isScreen = area?.id === "screen" && place.app == null && screens.screens.length > 1;
  const screenTabs = isScreen && screenLook === "tabs";
  const screenIn = isScreen && screenLook === "list" ? screens.screens.find((s) => s.id === place.screen) : undefined;
  const isInside = (place.app == null && place.thing != null && (part == null || layout === "rows")) || screenIn != null;

  const go = (to: Place) => {
    setHistory((h) => [...h, place]);
    setPlace(to);
  };
  // Back goes where the person came from; a page opened directly (a search result, a canvas
  // entry) goes back to the page that holds it: the app's list, the room, home.
  const back = () => {
    const last = history[history.length - 1];
    setHistory((h) => h.slice(0, -1));
    setPlace(last ?? (place.app != null ? { area: place.area, thing: place.thing } : isInside ? { area: place.area } : { area: undefined }));
    setMark(undefined);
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
    const inside = block != null && isSplit(holder) ? tabOf(block) : thing.title;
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
      go({ area: at.area.id, thing: "apps", app: "calls" });
    } else {
      go({ area: at.area.id, thing: isFurther ? thing.id : undefined });
    }
  };

  const openThing = (id: string) => {
    const holder = areas.find((a) => a.blocks.some((b) => b.thing === id && b.show !== "link")) ?? areas.find((a) => a.blocks.some((b) => b.thing === id));
    setQuery("");
    setMark(undefined);
    const isWholeThere = holder != null && !isSplit(holder) && holder.blocks.some((b) => b.thing === id && b.show === "full");
    go({ area: holder?.id ?? place.area, thing: isWholeThere ? undefined : (id as ThingId) });
  };

  const openArea = (id: string) => {
    setQuery("");
    setMark(undefined);
    setHistory([]);
    setPlace({ area: id });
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

  const tabOf = (b: Block) => b.tab ?? titleOf(b, battery);
  // Every page is drawn as an area: a part alone (the area's links are with the first), a thing
  // opened from another, the parts as rows, or the area as it is.
  const pageOf = (a: Area): Area => {
    if (part != null) {
      const links = part === parts[0] ? a.blocks.filter((b) => b.show === "link") : [];
      return { ...a, id: part.thing, title: layout === "tabs" ? a.title : titleOf(part, battery), blocks: [{ ...part, show: "full" }, ...links] };
    }
    if (place.thing != null) {
      const { id, title, icon, hue } = thingOf(place.thing);
      return { id, title, icon, hue, blocks: [{ thing: id, show: "full" }] };
    }
    return parts.length > 0 ? { ...a, blocks: a.blocks.map((b) => ({ ...b, show: "link" })) } : a;
  };
  const page = area != null ? pageOf(area) : undefined;
  const hasBack = place.app != null || isInside || (isHome && place.area != null);
  // Going from one part to another is no step to come back from.
  const showScreen = (screen: string | undefined) => {
    setMark(undefined);
    if (screenLook === "list") {
      go({ area: place.area, thing: place.thing, screen });
    } else {
      setPlace({ ...place, screen });
    }
  };
  const showPart = (thing: ThingId) => {
    setMark(undefined);
    setPlace({ area: place.area, thing });
  };

  const backButton = hasBack ? <IconButton icon={chevronLeft} label={strings.back} testID={`${testID}-back`} onPress={back} /> : null;
  const title = isSearching ? strings.search : place.app != null ? (system.apps.find((a) => a.id === place.app)?.name ?? strings.appName) : (screenIn?.name ?? page?.title ?? strings.appName);
  const other = hasElsewhere && area?.elsewhere != null && (part == null || part === parts[0]) ? area.elsewhere : undefined;
  const otherArea = areas.find((a) => a.id === other?.area);
  const bar = barMetrics(useMetrics("large").height);

  // With a sidebar, the bar holds the window's lights only (an empty toolbar keeps it a toolbar's
  // height), and Back and the page's name are in the card's header. Home first has no sidebar
  // for the lights to sit over, so its card stays under the bar, which holds Back and the name.
  const toolbar = isHome ? (
    <Toolbar label={strings.appName} testID={`${testID}-toolbar`}>
      {backButton}
      {place.area != null && !isSearching ? <ToolbarTitle title={title} subtitle={undefined} testID={`${testID}-title`} /> : null}
      <ToolbarSpace />
    </Toolbar>
  ) : <view role="none" />;

  const search = (
    <SearchField value={query} placeholder={strings.searchPlaceholder} label={strings.search} size="large" testID={`${testID}-search`}
      onChange={(q) => { setQuery(q); setMark(undefined); }} onSubmit={() => { if (hits[0]) { open(hits[0].placed.setting.id); } }} />
  );

  const content = isSearching ? (
    <SearchResults query={query} hits={hits} places={places} whereOf={whereOf} values={values} testID={`${testID}-results`}
      onOpen={open} onOpenThing={openThing} onChange={setValue} />
  ) : place.app != null ? (
    <AppPage appId={place.app} values={values} markedId={mark} testID={`${testID}-app`} onChange={setValue} />
  ) : page != null ? (
    <RoomPage key={screenLook === "page" ? page.id : (place.screen ?? page.id)} area={page} values={values} markedId={mark} testID={`${testID}-page`} onChange={setValue} onOpenArea={openArea}
      elsewhere={other != null && otherArea != null ? { area: otherArea, what: other.what } : undefined}
      onOpenThing={(id) => { setMark(undefined); go({ area: place.area, thing: id as ThingId }); }} onOpenApp={(id) => { setMark(undefined); go({ ...place, app: id }); }} />
  ) : (
    <HomePage structure={structure} values={values} testID={`${testID}-home`} onChange={setValue} onOpenArea={(id) => go({ area: id })} />
  );

  const tabs = layout === "tabs" && part != null && place.app == null && !isSearching ? (
    <Tabs role="none">
      <SegmentedControl label={strings.parts(area?.title ?? "")} options={parts.map((b) => ({ value: b.thing, label: tabOf(b) }))} value={part.thing} testID={`${testID}-tabs`} onChange={showPart} />
    </Tabs>
  ) : screenTabs && !isSearching ? (
    <Tabs role="none">
      <SegmentedControl label={strings.screens} options={[{ value: "all", label: strings.allScreens }, ...screens.screens.map((s) => ({ value: s.id, label: s.name }))]} value={place.screen ?? "all"} testID={`${testID}-tabs`}
        onChange={(v) => showScreen(v === "all" ? undefined : v)} />
    </Tabs>
  ) : null;

  // What a section's row has left for a picture: the window without its sidebar, a page of 620 points at
  // most, its margins and the row's own.
  const rowWidth = Math.min(620, width - (isHome ? 16 : 244)) - 72;

  return (
    <ScreensContext.Provider value={screens}>
    <ScreenViewContext.Provider value={{ look: screenLook, shownId: place.screen, onShow: showScreen }}>
    <RowWidthContext.Provider value={rowWidth}>
    <WindowFrame title={strings.appName} isAppWindow={isAppWindow} width={width} height={height} toolbar={toolbar} layout="unified" testID={testID}>
      <Body role="none">
        {!isHome ? (
          <SidePane role="none">
            <SearchBox role="none">{search}</SearchBox>
            <Keys ref={keysRef} role="none" focusable keys={KEYS} onKeyDown={onKey}>
              <AreaScroll ref={areasRef} role="list" aria-label={strings.areas} testID={`${testID}-areas`}>
                {structure.groups.map((group, gi) => (
                  <Group key={gi} role="none" $spaced={gi > 0}>
                    {group.areas.map((a) => {
                      const isOpen = !isSearching && a.id === place.area;
                      const partRows = isOpen && layout === "sidebar" ? parts : [];
                      return (
                        <AreaSpot key={a.id} ref={isOpen ? openAreaRef : undefined} role="none">
                          <AreaRow area={named(a)} contents={structure.showsContents ? contentsOf(named(a)) : undefined} initials={a.isOwnAccount ? system.userInitials : undefined}
                            isSelected={isOpen && partRows.length === 0} testID={`${testID}-area-${a.id}`} onPress={() => openArea(a.id)} />
                          {partRows.map((b) => (
                            <PartRow key={b.thing} title={tabOf(b)} isSelected={b === part} testID={`${testID}-part-${b.thing}`} onPress={() => showPart(b.thing)} />
                          ))}
                        </AreaSpot>
                      );
                    })}
                  </Group>
                ))}
              </AreaScroll>
            </Keys>
          </SidePane>
        ) : null}
        {isHome ? (
          <WindowContent isAlone testID={`${testID}-content`}>
            {place.area == null || isSearching ? <HomeSearch role="none">{search}</HomeSearch> : null}
            {tabs}
            <Keys ref={keysRef} role="none" focusable keys={KEYS} onKeyDown={onKey}>
              <PageScroll role="none" testID={`${testID}-scroll`}>{content}</PageScroll>
            </Keys>
          </WindowContent>
        ) : (
          <FullHeight role="none" style={{ mt: -bar.height }}>
            <WindowContent testID={`${testID}-content`}>
              <Header role="none" testID={`${testID}-header`} style={{ h: 2 * (bar.lightCentre - TOOLBAR_INSET) }}>
                {backButton}
                <HeaderTitle role="heading" testID={`${testID}-header-title`}>{title}</HeaderTitle>
              </Header>
              {tabs}
              <Keys role="none" focusable keys={KEYS} onKeyDown={onKey}>
                <PageScroll role="none" testID={`${testID}-scroll`}>{content}</PageScroll>
              </Keys>
            </WindowContent>
          </FullHeight>
        )}
      </Body>
    </WindowFrame>
    </RowWidthContext.Provider>
    </ScreenViewContext.Provider>
    </ScreensContext.Provider>
  );
};
