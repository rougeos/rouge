import { useLayoutEffect, useMemo, useRef, useState, type FC } from "react";
import { CommandWindow, useCommandRegistry } from "@rouge-kit/commands";
import { AppIcon, Button, Column, Dialog, Icon, IconButton, Pressable, Row, SearchField, Sidebar, Spinner, Toolbar, ToolbarSpace, ToolbarTitle, WindowContent, WindowFrame } from "@rouge-kit/components";
import { chartColumnIncreasing, chevronLeft, chevronRight, compass, libraryBig, packageOpen, searchX, panelLeft, refreshCw } from "@rouge-kit/icons";
import { native, useViewSize, type HostNode } from "@rouge-kit/react";
import { plural, t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { Discover } from "./discover.tsx";
import { AppPage } from "./appPage.tsx";
import type { AppPicture } from "./appDetails.ts";
import { AppTile } from "./appTile.tsx";
import { SettledButton } from "./settledButton.tsx";
import { PictureDialog } from "./pictureDialog.tsx";
import { ScreenshotDialog } from "./screenshotDialog.tsx";
import { JobNotice } from "./jobNotice.tsx";
import { Product } from "./product.tsx";
import { categories, selections } from "./categories.ts";
import { FindApps, STORE_KEYMAP, STORE_MENUS } from "./commands.ts";
import { StoreCommands } from "./storeCommands.tsx";
import { useMarket, type Action, type Listing, type Selection, type LiveMarket } from "./useMarket.ts";

//
// Props.
//

interface AppStoreProps {
  readonly isAppWindow?: boolean;
  readonly width?: number;
  readonly height?: number;
  readonly testID: string;
  readonly defaultSection?: string;
  readonly defaultQuery?: string;
  readonly defaultItem?: string;
}

interface Visit {
  readonly section: string;
  readonly query: string;
  readonly item?: string;
  readonly selection?: Selection;
  readonly publisher?: string;
  readonly limit: number;
  readonly top: number;
}

//
// Style.
//

const SearchBox = tiwi.view`
  w-[220px]
  shrink
`;

const Body = tiwi(Row)`
  w-full
  h-full
  min-h-0
`;

const Rail = tiwi(Column)`
  w-[190px]
  shrink-0
  h-full
`;

const Scroll = tiwi.scroll`
  grow
  min-h-0
  w-full
  scroll-bar-inset-y-[4.5px]
`;

const Page = tiwi(Column)`
  w-full
  gap-4
  ${{ compact: { yes: "p-4", no: `
      px-6
      py-5
    ` } }}
`;

const Heading = tiwi.text`
  text-[30px]
  leading-9
  text-primary
  font-bold
`;

const Header = tiwi(Row)`
  items-center
  gap-3
`;

const Title = tiwi(Column)`
  flex-1
  gap-1
`;

const Selection = tiwi(Pressable)`
  flex
  flex-row
  items-center
  gap-4
  w-full
  p-5
  rounded-2xl
  corner-continuous
  bg-fill-1
  active:bg-fill-3
  focus-visible:ring-2
  ring-focus-ring
`;

const ShelfTitle = tiwi.text`
  text-[19px]
  leading-6
  font-bold
  text-primary
`;

const CollectionName = tiwi.text`
  text-[23px]
  leading-7
  font-bold
  text-primary
`;

const Subhead = tiwi.text`
  text-[14px]
  leading-5
  text-secondary
  whitespace-normal
`;

const Pair = tiwi(Row)`
  gap-3
  w-full
`;

const Empty = tiwi(Column)`
  flex-1
  justify-center
  items-center
  gap-2
  p-6
`;

const Status = tiwi.text`
  text-[21px]
  leading-7
  font-semibold
  text-primary
  text-center
`;

const Hint = tiwi.text`
  max-w-[340px]
  text-center
  text-[14px]
  leading-5
  text-secondary
  whitespace-normal
`;

const Grid = tiwi(Column)`
  gap-3
  w-full
`;

// The last empty cell takes the same horizontal padding as an AppTile.
const Spacer = tiwi.view`
  flex-1
  px-3
`;

const Footer = tiwi(Row)`
  justify-center
  gap-3
  items-center
`;

//
// Component.
//

export const AppStore: FC<AppStoreProps> = props => {
  const { isAppWindow, width = 1024, height = 724, testID, defaultSection, defaultQuery, defaultItem } = props;
  const [confirmation, setConfirmation] = useState<{ app: Listing; action: "start" | "remove"; copy?: NonNullable<LiveMarket["store"]["page"]>["installed"] }>();
  const first: Visit = { section: "discover", query: "", limit: 24, top: 0 };
  const [trail, setTrail] = useState<Visit[]>(() => {
    const start = [first];
    if (defaultQuery || defaultSection) start.push({ ...first, section: defaultSection ?? "search", query: defaultQuery ?? "" });
    if (defaultItem) start.push({ ...start.at(-1)!, item: defaultItem });
    return start;
  });
  const current = trail.at(-1)!;
  const { query, section, item, publisher, limit, top } = current;
  const { apps, sample, state, recent, jobs, failed, isOffline, group, change, live } = useMarket(current);
  const body = useRef<HostNode>(null);
  const registry = useCommandRegistry(STORE_KEYMAP, isAppWindow ? STORE_MENUS : undefined);
  const measured = useViewSize(body, { when: "settled" });
  function stateOf(app: Listing) {
    return live ? live.stateOf(app.id, app.source) : state[app.id];
  }
  const [shot, setShot] = useState<number>();
  const returnToPage = useRef(false);
  const [isBrowsing, setBrowsing] = useState(false);
  const space = isAppWindow && measured ? measured.width : width;
  const isCompact = space < 800;
  // The sidebar takes a part of it: under this the text of an app's page would be as narrow as its cards.
  const hasColumns = space >= 900;
  const scroll = useRef<HostNode>(null);
  const offset = useRef(0);
  const page = JSON.stringify([section, query, item, publisher]);
  const [pressed, setPressed] = useState<{ id: string; page: string }>();
  useLayoutEffect(() => {
    if (isBrowsing) return;
    // Back can disable its own button. Give the keyboard to the restored page,
    // without taking it from a search while the person is still typing.
    if (returnToPage.current && scroll.current) native.focus(scroll.current);
    returnToPage.current = false;
    if (scroll.current && top) native.scrollTo(scroll.current, 0, top);
    offset.current = top;
  }, [page, isBrowsing]);
  function visit(next: Visit) {
    const before = trail.slice(0, -1);
    if (next.section !== "search" || section !== "search" || next.item) {
      before.push({ ...current, top: offset.current });
    }
    setTrail([...before, next]);
    setBrowsing(false);
  }
  function toggleBrowse() {
    if (!isBrowsing) setTrail([...trail.slice(0, -1), { ...current, top: offset.current }]);
    setBrowsing(!isBrowsing);
  }
  function back() {
    returnToPage.current = true;
    if (isBrowsing) setBrowsing(false);
    else setTrail(old => old.length > 1 ? old.slice(0, -1) : old);
  }
  function browse(id: string) {
    if (id === "discover") {
      setTrail([first]);
      setBrowsing(false);
    } else if (!item && section === id) setBrowsing(false);
    else visit({ ...first, section: id });
  }
  function select(app: Listing) {
    const selection = live?.selectionFor(app);
    // While the list is read again there is no offer to open. The press waits for the answer.
    if (live && !selection) return setPressed({ id: app.id, page });
    setPressed(undefined);
    visit({ ...current, item: app.id, selection, top: 0 });
  }
  function request(app: Listing, action: Action) {
    if (action === "remove" || (action === "start" && state[app.id] === "new" && app.mustCloseToUpdate)) {
      setConfirmation({ app, action, copy: live?.store.page?.installed });
    } else change(app.id, action);
  }
  function search(text: string) {
    if (text) visit({ ...first, section: "search", query: text });
    else {
      setBrowsing(false);
      setTrail(old => old.slice(0, old.findLastIndex(route => route.section !== "search") + 1));
    }
  }
  const selected = live ? live.selected : apps?.find(app => app.id === item);
  // A page with no chosen source is one of an app that was installed and is not now. It takes
  // the source that a press on the app's tile would take.
  const offering = live?.store.page;
  const unchosen = offering?.choices?.status === "choose" && !offering.selection.offer ? offering.choices : undefined;
  useLayoutEffect(() => {
    const row = unchosen?.available[0];
    const selection = row && unchosen.choose(row);
    if (selection && selection.id === item) setTrail(old => [...old.slice(0, -1), { ...old.at(-1)!, selection }]);
  }, [unchosen, item]);
  // The apps are listed again when a job ends. The page that is drawn stays meanwhile, and a
  // failure shows on it at once. Its buttons come from the reading that is current, so it has
  // none until the next one is there (T3094).
  const drawn = useRef<{ item: string; app: Listing; store: LiveMarket["store"] }>(undefined);
  const kept = live && !live.store.failure && live.store.isStale && drawn.current?.item === item
    ? drawn.current : undefined;
  useLayoutEffect(() => {
    if (live && item && selected && !live.store.isStale && live.store.page) {
      drawn.current = { item, app: selected, store: live.store };
    }
  });
  const selectedJob = jobs.find(job => job.id === selected?.id && job.source === selected?.source);
  const [category, view] = section.split("/");
  const subject = categories.findIndex(c => c.id === category);
  const shelf = sample?.categories[subject];
  const selection = selections[subject];
  const showsChart = !!shelf && view !== "selection";
  const collection = ["draw", "sound", "field"].indexOf(section);
  const matches = useMemo(() => {
    if (!apps) return [];
    if (live) return apps;
    if (section === "search") {
      const needle = query.toLocaleLowerCase().trim();
      const terms = needle.split(/\s+/);
      return apps.filter(app => {
        const keywords = [app.name, app.id, app.summary, app.publisher, app.description, categories[app.category].label.toString()].join(" ").toLocaleLowerCase();
        return terms.every(term => keywords.includes(term));
      }).sort((a, b) => Number(b.name.toLocaleLowerCase().startsWith(needle)) - Number(a.name.toLocaleLowerCase().startsWith(needle)));
    }
    if (section === "publisher") {
      const names = new Intl.Collator(undefined, { numeric: true });
      return apps.filter(app => app.publisher === publisher).sort((a, b) => names.compare(a.name, b.name));
    }
    if (section === "discover") return apps;
    if (section === "updates") {
      return apps.filter(app => state[app.id] === "new");
    }
    if (section === "library") return apps.filter(app => app.isSystem || ["ready", "installed", "new"].includes(state[app.id]));
    if (section === "picks") return sample?.picks ?? [];
    if (section === "chart") return sample?.chart ?? [];
    if (collection >= 0) return apps.filter(app => app.category === [0, 2, 4][collection]).slice(0, 8);
    if (shelf) return showsChart ? shelf.chart : shelf.picks;
    return apps.filter(app => app.category === subject);
  }, [live, apps, sample, shelf, showsChart, section, subject, collection, query, publisher, state]);
  const title = section === "search" ? t`Search Results`
    : section === "publisher" ? publisher
    : section === "chart" ? t`Top Apps`
    : shelf && !showsChart ? selection.title
    : section === "updates" ? t`Updates`
    : section === "library" ? t`Library`
    : section === "picks" ? t`This Week’s Picks`
    : collection >= 0 ? [t`Draw Something New`, t`Find Your Sound`, t`Out in the Field`][collection]
    : categories[subject]?.label ?? t`Discover`;
  const count = live?.total ?? matches.length;
  // The sample has at most one pending update. Staged apps are already in history.
  const available = section === "updates" ? matches[0] : undefined;
  const isUpdating = live ? live.hasActiveUpdate : !!available && jobs.some(job => job.id === available.id);
  const intro = live && section === "updates"
    ? group?.isAutomatic ? t`Updating automatically.`
    : group || isUpdating ? t`Update in progress.`
    : !live.canCheckUpdates ? t`Update information is incomplete.`
    : available && !live.store.canManage ? t`This version of Software can show available updates but can’t install them.`
    : available ? t`Manage automatic app updates in Settings.`
    : recent.some(update => stateOf(update.app) === "ready")
      ? t`Updates are installed. Some apps need to be reopened.` : t`No updates available.`
    : section === "updates"
    ? group?.updateNow ? t`Updating automatically. Update All continues the same download.`
    : group?.isAutomatic ? t`Taking over the current download…`
    : group ? t`Updating now. Automatic updates are still on.`
    : isUpdating ? t`Update in progress.`
    : available ? t`Manage automatic app updates in Settings.`
    : recent.some(update => state[update.app.id] === "ready")
      ? t`Updates are installed. Some apps need to be reopened.` : t`Your apps are up to date.`
    : shelf ? selection.summary
    : section === "chart" ? t`Most downloaded this week`
    : section === "library" ? t`Apps installed on this device.`
    : collection >= 0 ? [t`From a pencil draft to a print-ready illustration.`, t`Record a melody and build a mix around it.`, t`Pack a guide for your next walk under the stars.`][collection]
    : t`${plural(count, { one: "# app", other: "# apps" })}`;
  const isCatalog = section === "discover" || section === "search";
  const isReading = live && !item && isCatalog && !count && (live.isReading ||
    live.store.refreshState?.status.kind === "following");
  const isUnavailable = !!live?.store.failure;
  const isEmpty = live ? !apps && !isUnavailable && !kept : !apps?.length;
  const isMissing = live && isCatalog && !item && !count && (live.hasMissing || live.actions.catalogs.isStale);
  const missingHint = live?.missingReason && {
    offline: t`You’re offline. Connect to a network to get all apps.`,
    metered: t`This network is metered. Connect to another network to get all apps.`,
    failed: t`Software couldn’t get every list of apps. Try again in a few minutes.`,
    fetching: t`More apps are still loading.`,
  }[live.missingReason];
  const isFetching = !isUnavailable && isMissing && live?.missingReason === "fetching";
  const isBlank = live && !item && !count && isCatalog && section !== "search";
  const hasNoMatches = !selected && section === "search" && !count;
  const emptyTitle = isUnavailable ? t`Software Unavailable`
    : isReading ? t`Reading the Catalog`
    : isFetching ? t`Loading the Catalog`
    : isMissing ? t`Catalog Unavailable`
    : !apps ? t`Loading the Catalog` : hasNoMatches ? t`No Matching Apps` : t`No Apps Available`;
  const emptyHint = isUnavailable ? t`Couldn’t read the list of installed apps. Try again.`
    : isReading ? t`Checking your app sources.`
    : isFetching && section !== "search" ? t`Getting the list of apps for the first time. This may take a moment.`
    : isMissing ? missingHint ?? t`Software couldn’t read every source. Try again to check the catalog.`
    : !apps ? t`Getting the list of apps for the first time. This may take a moment.`
    : hasNoMatches && live ? t`Try another app name or ID.`
    : hasNoMatches ? t`Try another name, activity or publisher.`
    : t`This catalog is empty. New apps will appear here when they become available.`;
  const columns = isCompact || section === "chart" || section === "updates" ? 1 : 2;
  const pictures = !sample || !selected?.publisher ? []
    : selected === sample.items[0] ? [sample.art.CHART, sample.art.ECLIPSE] : sample.art.SCREENS[selected.category];
  // The redesigned page (T3124), with the pictures that a catalog lists for the app.
  const hasNewPage = !!sample?.hasPages;
  const shots: readonly AppPicture[] = selected?.details?.pictures ??
    pictures.map(source => ({ source, width: 480, height: 284 }));
  // Opening a confirmation causes a render, so the action itself is
  // renewed. Dismiss the sheet if the original installed copy went away.
  // What was pressed during a reread opens with the answer's offer. An app that the answer no
  // longer has opens nothing, and neither does a row of a page that the person has left.
  const isRereading = !!live && !live.store.failure &&
    (live.store.isStale || live.actions.catalogs.isStale || live.isReading);
  useLayoutEffect(() => {
    if (!pressed) return;
    const app = pressed.page === page ? matches.find(app => app.id === pressed.id) : undefined;
    const selection = app && live?.selectionFor(app);
    if (selection) visit({ ...current, item: pressed.id, selection, top: 0 });
    if (selection || pressed.page !== page || !isRereading) setPressed(undefined);
  }, [pressed, page, matches, live, isRereading]);
  useLayoutEffect(() => {
    if (live && confirmation && (confirmation.copy !== live.store.page?.installed || !live.actions.remove)) {
      setConfirmation(undefined);
    }
  }, [live, confirmation]);
  const canGoBack = trail.length > 1 || isBrowsing;
  // A dialog over the window takes it: nothing behind it is searched or left.
  const isCovered = !!confirmation || shot !== undefined;
  const name = confirmation?.app.name;
  const isRemoving = confirmation?.action === "remove";
  const sidebar = (
    <Sidebar
      label={t`Browse`}
      selected={category}
      sections={[
        { id: "main", items: [
          { id: "discover", label: t`Discover`, icon: compass },
          ...live ? [] : [{ id: "chart", label: t`Top Apps`, icon: chartColumnIncreasing }],
          { id: "library", label: t`Library`, icon: libraryBig },
          { id: "updates", label: t`Updates`, icon: refreshCw },
        ] },
        ...live ? [] : [{ id: "subjects", title: t`Categories`, items: categories }],
      ]}
      rowHeight={32}
      topInset={12}
      className="flex-1"
      onSelect={browse}
      onPressSelected={browse}
    />
  );
  return (
    <CommandWindow registry={registry}>
      <WindowFrame
        title={t`Software`}
        isAppWindow={isAppWindow}
        layout="unified"
        width={width}
        height={height}
        testID={testID}
        toolbar={
          <Toolbar label={t`Software`}>
            {isCompact && !isEmpty && (
              <IconButton label={isBrowsing ? t`Hide Sidebar` : t`Show Sidebar`} icon={panelLeft}
                isChecked={isBrowsing} onPress={toggleBrowse} />
            )}
            <IconButton label={t`Back`} icon={chevronLeft} isDisabled={!canGoBack} onPress={back} />
            <ToolbarTitle title={t`Software`} />
            <ToolbarSpace />
            {live && <IconButton label={t`Reload`} icon={refreshCw}
              isDisabled={live.store.isLoading} onPress={live.store.reload} />}
            <SearchBox>
              <SearchField findCommand={isCovered ? undefined : FindApps} isDisabled={isEmpty} value={query}
                label={t`Search apps`} variant="light" testID={`${testID}-search`} onChange={search} />
            </SearchBox>
          </Toolbar>
        }
      >
        <Body ref={body}>
          {!isCompact && !isEmpty && <Rail>{sidebar}</Rail>}
          <WindowContent isAlone={isCompact || isEmpty}>
            {isCompact && isBrowsing ? sidebar : isEmpty || hasNoMatches || isBlank || isReading || isMissing || isUnavailable ? (
              <Empty ref={scroll} focusable role="status" aria-label={emptyTitle} aria-description={emptyHint}>
                {(isReading || isFetching || (!apps && !isUnavailable)) ? <Spinner label={emptyTitle} size={32} /> : <Icon icon={hasNoMatches ? searchX : packageOpen} size={40} className="text-secondary" />}
                <Status>{emptyTitle}</Status>
                <Hint>{emptyHint}</Hint>
                {(isUnavailable || isMissing) && live && !isReading && !isFetching &&
                  <Button onPress={live.store.reload}><Tr>Try Again</Tr></Button>}
                {hasNoMatches && <Button onPress={() => search("")}><Tr>Clear Search</Tr></Button>}
              </Empty>
            ) : (
              <Scroll key={page} ref={scroll} focusable role="main" aria-label={selected?.name ?? title} onScroll={position => { offset.current = position.y; }}>
                <Page $compact={isCompact ? "yes" : "no"}>
                  {selected && hasNewPage ? (
                    <AppPage
                      key={selected.id}
                      app={selected}
                      pictures={selected.isSystem ? [] : shots}
                      siblings={selected.publisher ? apps!.filter(app => app.publisher === selected.publisher && app !== selected) : []}
                      state={stateOf(selected)}
                      stage={selectedJob?.stage}
                      percent={selectedJob?.stage === "downloading" ? selectedJob.downloadPercent : undefined}
                      hasFailed={!!failed?.includes(selected.id)}
                      isOffline={!!isOffline}
                      isCompact={isCompact}
                      hasColumns={hasColumns}
                      onPublisher={publisher => visit({ ...first, section: "publisher", publisher })}
                      onSelect={select}
                      onEnlarge={setShot}
                      onChange={action => request(selected, action)}
                    />
                  ) : selected ? (
                    <Product
                      app={kept?.app ?? selected}
                      live={live && kept ? { ...live, store: kept.store } : live}
                      state={stateOf(selected)}
                      isCompact={isCompact}
                      isSample={!!sample}
                      stage={selectedJob?.stage}
                      isGroupUpdate={!!selectedJob?.group}
                      screenshots={pictures}
                      onChooseSource={selection => {
                        if (selection.id === item) setTrail([...trail.slice(0, -1), { ...current, selection }]);
                      }}
                      onPublisher={publisher => visit({ ...first, section: "publisher", publisher })}
                      onEnlarge={setShot}
                      onChange={action => request(selected, action)}
                    />
                  ) : section === "discover" && sample ? (
                    <>
                      {!isCompact && <Heading role="heading"><Tr>Discover</Tr></Heading>}
                      <Discover art={sample.art} featured={sample.items[0]} picks={sample.picks} chart={sample.chart}
                        isCompact={isCompact} onSelect={select} onBrowse={browse} />
                    </>
                  ) : (
                    <>
                      <Header>
                        <Title>
                          <Heading role="heading">{title}</Heading>
                          {!showsChart && <Subhead>{intro}</Subhead>}
                        </Title>
                        {section === "updates" && group?.updateNow && (
                          <Button variant="primary" onPress={group.updateNow}><Tr>Update All</Tr></Button>
                        )}
                        {section === "updates" && group?.cancel && (
                          <SettledButton isInPlaceOfAnother onPress={group.cancel}><Tr>Cancel</Tr></SettledButton>
                        )}
                        {live && !group && available && live.updates.updateAll && (
                          <SettledButton variant="primary" isInPlaceOfAnother={!!live.updates.request?.cancelReply}
                            onPress={live.updates.updateAll}><Tr>Update All</Tr></SettledButton>
                        )}
                        {!live && !group && available && !isUpdating && (
                          <Button variant="primary" onPress={() => request(available, "start")}><Tr>Update All</Tr></Button>
                        )}
                      </Header>
                      {live && section === "updates" && (
                        <JobNotice controller={live.updates} isStillOpen={false}
                          isUpToDate={live.canCheckUpdates && !available && !live.hasActiveUpdate && !group} />
                      )}
                      {live && isCatalog && live.hasMissing && <Subhead role="status">{missingHint ?? t`Some app sources are unavailable.`}</Subhead>}
                      {live && section === "library" && live.store.inventory?.imageApps !== "known" &&
                        <Subhead role="status"><Tr>Some system apps may be missing.</Tr></Subhead>}
                      {showsChart && (
                        <>
                          <Selection label={selection.title} description={selection.summary}
                            onPress={() => browse(`${category}/selection`)}>
                            <Title>
                              <CollectionName>{selection.title}</CollectionName>
                              <Subhead>{selection.summary}</Subhead>
                            </Title>
                            {shelf.picks.slice(0, 3).map(app => (
                              <AppIcon key={app.id} icon={app.icon} size={56} />
                            ))}
                            <Icon icon={chevronRight} size={18} className="text-secondary" />
                          </Selection>
                          <Header>
                            <ShelfTitle role="heading"><Tr>Top Apps</Tr></ShelfTitle>
                            <Subhead><Tr>Most downloaded this week</Tr></Subhead>
                          </Header>
                        </>
                      )}
                      {count > 0 && <Grid>
                        {matches.slice(0, limit).map((firstApp, i) => i % columns === 0 && (
                          <Pair key={firstApp.id}>
                            {matches.slice(i, i + columns).map((app, j) => {
                              const job = jobs.find(job => job.id === app.id && job.source === app.source);
                              const currentState = stateOf(app);
                              const stage = job?.stage;
                              const status = app.isSystem ? t`System App`
                                : stage === "removing" ? t`Removing…`
                                : stage === "installing" ? t`Installing…`
                                : stage === "downloading" ? t`Downloading…`
                                : stage === "preparing" ? t`Preparing…`
                                : stage === "waiting" ? t`Waiting…`
                                : currentState === "new" ? t`Update available`
                                : currentState === "ready" ? t`Ready on next launch`
                                : currentState === "installed" ? t`Installed` : undefined;
                              return (
                                <AppTile
                                  key={app.id}
                                  app={app}
                                  rank={section === "chart" || showsChart ? i + j + 1 : undefined}
                                  isBusy={!!job}
                                  percent={stage === "downloading" ? job?.downloadPercent : undefined}
                                  status={status}
                                  showsPublisher={!publisher && !showsChart}
                                  onPress={() => select(app)}
                                />
                              );
                            })}
                            {columns === 2 && i + 1 === count && <Spacer />}
                          </Pair>
                        ))}
                      </Grid>}
                      {section === "updates" && recent.length > 0 && (
                        <>
                          <ShelfTitle role="heading"><Tr>Recently Updated</Tr></ShelfTitle>
                          <Grid>
                            {recent.map(({ app, daysAgo }) => {
                              const updated = daysAgo === undefined ? t`Updated recently` : t`${plural(daysAgo, { _0: "Updated today", _1: "Updated yesterday", other: "Updated # days ago" })}`;
                              return (
                                <Pair key={app.id}>
                                  <AppTile
                                    app={app}
                                    status={stateOf(app) === "ready" ? t`${updated} · Ready on next launch` : updated}
                                    showsPublisher
                                    onPress={() => select(app)}
                                  />
                                </Pair>
                              );
                            })}
                          </Grid>
                        </>
                      )}
                      {limit < count && (
                        <Footer>
                          <Subhead>{t`${limit} of ${count}`}</Subhead>
                          <Button onPress={() => setTrail([...trail.slice(0, -1), { ...current, limit: limit + 24 }])}>
                            <Tr>Show More</Tr>
                          </Button>
                        </Footer>
                      )}
                    </>
                  )}
                </Page>
              </Scroll>
            )}
          </WindowContent>
        </Body>
        {selected && hasNewPage && shot !== undefined && shots[shot] && (
          <PictureDialog name={selected.name} pictures={shots} index={shot} width={space}
            height={isAppWindow && measured ? measured.height : height}
            onSelect={setShot} onClose={() => setShot(undefined)} />
        )}
        {selected && !hasNewPage && shot !== undefined && pictures[shot] && (
          <ScreenshotDialog
            name={selected.name}
            images={pictures}
            index={shot}
            width={width}
            height={height}
            onSelect={setShot}
            onClose={() => setShot(undefined)}
          />
        )}
        {confirmation && (!live || (confirmation.copy && confirmation.copy === live.store.page?.installed && live.actions.remove)) && (
          <Dialog
            title={isRemoving ? t`Remove App?` : t`Close App to Update?`}
            description={isRemoving
              ? t`“${name}” will be removed. Its data and settings will stay on this device.`
              : t`“${name}” needs to close to install the update. Save your work before continuing.`}
            confirmLabel={isRemoving ? t`Remove` : t`Close and Update`}
            loss={isRemoving ? "chosen" : "warned"}
            onConfirm={() => {
              change(confirmation.app.id, confirmation.action);
              setConfirmation(undefined);
            }}
            onCancel={() => setConfirmation(undefined)}
          />
        )}
        <StoreCommands canGoBack={canGoBack && !isCovered} onBack={back} />
      </WindowFrame>
    </CommandWindow>
  );
};
