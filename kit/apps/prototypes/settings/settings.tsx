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
import { barMetrics, Row, IconButton, SearchField, Toolbar, ToolbarSpace, ToolbarTitle, TOOLBAR_INSET, useMetrics, WindowContent, WindowFrame } from "@rouge-kit/components";
import { placedOf, thingOf, type ThingId } from "./catalog.ts";
import { searchSettings, searchThings } from "./search.ts";
import { areasOf, contentsOf, STRUCTURES, type Area, type StructureId } from "./structures.ts";
import { homeOf } from "./test-list.ts";
import { useSettingValues, type SettingValue } from "./useSettingValues.ts";
import { isShown, summaryOf } from "./shown.ts";
import { useBatteryStatus } from "./useBatteryStatus.ts";
import { useSystem } from "./useSystem.ts";
import { AppPage } from "./appPage.tsx";
import { AccountRow } from "./accountRow.tsx";
import { AreaRow } from "./areaRow.tsx";
import { HomePage } from "./homePage.tsx";
import { RoomPage } from "./roomPage.tsx";
import { SearchResults } from "./searchResults.tsx";
import { strings } from "./strings.ts";

//
// Types.
//

interface Place {
  /** The area shown; none for the home page. */
  readonly area: string | undefined;
  /** A thing opened from the area, a step further in. */
  readonly thing?: ThingId;
  /** An app's page, opened from the list of apps. */
  readonly app?: string;
}

//
// Props.
//

export interface SettingsProps {
  readonly structure: StructureId;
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
  inactive:text-tertiary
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
  const { structure: structureId, initialPlace, initialQuery = "", initialMark, initialValues, width = 980, height = 680, isAppWindow, testID = "settings" } = props;
  const structure = STRUCTURES[structureId];
  // Without a battery (a desktop), the battery's room is named for what is left in it: power. Only
  // "no battery" does this: a battery that cannot be read just now keeps its room and its name.
  const system = useSystem();
  const battery = useBatteryStatus();
  const hasBattery = battery.status !== "noBattery";
  const named = (a: Area): Area => hasBattery || a.withoutBattery == null ? a : { ...a, ...a.withoutBattery };
  const areas = areasOf(structure).map(named);
  const isHome = structure.nav === "home";
  const { values, setValue } = useSettingValues(initialValues);
  const [place, setPlace] = useState<Place>(initialPlace ?? { area: isHome ? undefined : areas[0]!.id });
  const [history, setHistory] = useState<readonly Place[]>([]);
  const [query, setQuery] = useState(initialQuery);
  const [mark, setMark] = useState<string | undefined>(initialMark);
  const keysRef = useRef<HostNode>(null);

  const hits = useMemo(() => searchSettings(query).filter((h) => isShown(h.placed.setting, battery, system)), [query, battery, system]);
  const places = useMemo(() => searchThings(query).map((t) => ({
    ...t,
    title: t.id === "battery" && !hasBattery ? strings.noBattery : t.title,
    summary: summaryOf(t, battery, system),
  })), [query, battery, system, hasBattery]);
  const isSearching = query.trim() !== "";

  // The keys go to the window's content from the start, so that typing needs no click first.
  useEffect(() => {
    if (keysRef.current) {
      native.focus(keysRef.current);
    }
  }, []);

  const go = (to: Place) => {
    setHistory((h) => [...h, place]);
    setPlace(to);
  };
  // Back goes where the person came from; a page opened directly (a search result, a canvas
  // entry) goes back to the page that holds it: the app's list, the room, home.
  const back = () => {
    const last = history[history.length - 1];
    setHistory((h) => h.slice(0, -1));
    setPlace(last ?? (place.app != null ? { area: place.area, thing: place.thing } : place.thing != null ? { area: place.area } : { area: undefined }));
    setMark(undefined);
  };

  // Where a setting is in this structure, in words: the area, then the thing when it is a step in.
  const whereOf = (id: string) => {
    const at = homeOf(structure, id);
    const { thing } = placedOf(id);
    if (!at) {
      return thing.title;
    }
    return at.area.title === thing.title ? at.area.title : `${at.area.title} › ${thing.title}`;
  };

  const open = (id: string) => {
    const at = homeOf(structure, id);
    const { setting, thing, group } = placedOf(id);
    if (!at) {
      return;
    }
    const block = at.area.blocks.find((b) => b.thing === thing.id);
    const isInside = block?.show === "link" || (block?.show === "essentials" && group >= thing.essentials);
    setQuery("");
    setMark(id);
    if (setting.isDeeper) {
      go({ area: at.area.id, thing: "apps", app: "calls" });
    } else {
      go({ area: at.area.id, thing: isInside ? thing.id : undefined });
    }
  };

  const openThing = (id: string) => {
    const holder = areas.find((a) => a.blocks.some((b) => b.thing === id && b.show !== "link")) ?? areas.find((a) => a.blocks.some((b) => b.thing === id));
    setQuery("");
    setMark(undefined);
    go({ area: holder?.id ?? place.area, thing: holder?.blocks.some((b) => b.thing === id && b.show === "full") ? undefined : (id as ThingId) });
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

  const area: Area | undefined = areas.find((a) => a.id === place.area);
  // A thing opened from a room is drawn as an area of that one thing.
  const page: Area | undefined = place.thing != null
    ? { id: place.thing, title: thingOf(place.thing).title, icon: thingOf(place.thing).icon, hue: thingOf(place.thing).hue, blocks: [{ thing: place.thing, show: "full" }] }
    : area;
  const hasBack = place.thing != null || place.app != null || (isHome && place.area != null);

  const backButton = hasBack ? <IconButton icon={chevronLeft} label={strings.back} testID={`${testID}-back`} onPress={back} /> : null;
  const title = isSearching ? strings.search : place.app != null ? (system.apps.find((a) => a.id === place.app)?.name ?? strings.appName) : (page?.title ?? strings.appName);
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
    <RoomPage key={page.id} area={page} values={values} markedId={mark} testID={`${testID}-page`} onChange={setValue}
      onOpenThing={(id) => { setMark(undefined); go({ area: place.area, thing: id as ThingId }); }} onOpenApp={(id) => { setMark(undefined); go({ ...place, app: id }); }} />
  ) : (
    <HomePage structure={structure} values={values} testID={`${testID}-home`} onChange={setValue} onOpenArea={(id) => go({ area: id })} />
  );

  return (
    <WindowFrame title={strings.appName} isAppWindow={isAppWindow} width={width} height={height} toolbar={toolbar} layout="unified" testID={testID}>
      <Body role="none">
        {!isHome ? (
          <SidePane role="none">
            <SearchBox role="none">{search}</SearchBox>
            <Keys ref={keysRef} role="none" focusable keys={KEYS} onKeyDown={onKey}>
              <AreaScroll role="list" aria-label={strings.areas} testID={`${testID}-areas`}>
                {structure.groups.map((group, gi) => (
                  <Group key={gi} role="none" $spaced={gi > 0}>
                    {group.areas.map((a) => {
                      const row = { isSelected: !isSearching && a.id === place.area, testID: `${testID}-area-${a.id}`, onPress: () => openArea(a.id) };
                      return a.isOwnAccount
                        ? <AccountRow key={a.id} name={system.userName} initials={system.userInitials} title={a.title} isSelected={row.isSelected} testID={row.testID} onPress={row.onPress} />
                        : <AreaRow key={a.id} area={named(a)} contents={structure.showsContents ? contentsOf(named(a)) : undefined} isSelected={row.isSelected} testID={row.testID} onPress={row.onPress} />;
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
              <Keys role="none" focusable keys={KEYS} onKeyDown={onKey}>
                <PageScroll role="none" testID={`${testID}-scroll`}>{content}</PageScroll>
              </Keys>
            </WindowContent>
          </FullHeight>
        )}
      </Body>
    </WindowFrame>
  );
};
