// A Settings-like window for the header navigation's options (T545), laid out as the Settings
// design is (T372): the unified layout, a sidebar of areas 236 pt wide with the search field at
// its top just under the window's lights, and the content's card at full height (owner, T372:
// "Content should be full height, like the messages app."), drawn over the bar's place so that
// its header sits beside the lights and the toolbar's button over the sidebar (owner, 2026-12-23:
// "add a button in the toolbar, above the sidebar, so that I can see how this now header component
// aligns with toolbars"). The header is one of four patterns (`pattern`) in one look (`look`,
// headerLook.ts), in a window of one of four shapes (windowShape.ts); every other part of the window
// is the same, so they can be compared on the same pages. In the Toolbar shape the header is in the
// window's bar and the card under it (toolbarHeader.tsx), the search field there too if the look says.
//
// What happens on a page change: the content is the new page's at once, from its top (no
// entrance animation, D63, components' rule 36), and the title takes the old one's place with the
// blur cross-fade (CrossFade, D214). Back and Forward are commands (commands.ts): Command-[ and
// Command-], the Go menu, the header's buttons. While a search shows its results, Back leaves
// them for the page that was showing. An area chosen in the sidebar shows that area's own page.
//
// Where the place lives: in the entry's database (usePagePlace.ts), one row a window, as an app
// would keep it so that the window reopens on the same page (D501).
import { useMemo, useState, type FC } from "react";
import { tiwi } from "@rouge-kit/style";
import { CommandWindow, useCommandRegistry } from "@rouge-kit/commands";
import { IconButton, Row, SearchField, Sidebar, WindowContent, WindowFrame, type SidebarSection } from "@rouge-kit/components";
import { circleQuestionMark, ellipsis, panelLeftClose } from "@rouge-kit/icons";
import { t } from "@rouge-kit/intl";
import { PAGE_KEYMAP, PAGE_MENUS } from "./commands.ts";
import { AREAS, PAGES, pathOf, searchPages } from "./pages.ts";
import { usePagePlace, type PagePath } from "./usePagePlace.ts";
import type { HeaderAction } from "./actionsHeader.tsx";
import { BackButton } from "./backButton.tsx";
import { BackHeader } from "./backHeader.tsx";
import { HistoryButtons } from "./historyButtons.tsx";
import { HistoryHeader } from "./historyHeader.tsx";
import { PageBody } from "./pageBody.tsx";
import { PageCommands } from "./pageCommands.tsx";
import { titleText } from "./headerLook.ts";
import { PageHeading } from "./pageHeading.tsx";
import { ParentButton } from "./parentButton.tsx";
import { ParentHeader } from "./parentHeader.tsx";
import { PathHeader } from "./pathHeader.tsx";
import { SearchResults } from "./searchResults.tsx";
import { ToolbarHeader } from "./toolbarHeader.tsx";
import { contentInShape, lookInShape, shapeMetrics, type HeaderPattern, type HeaderPreview } from "./windowShape.ts";

//
// Constants.
//

export const PATTERNS: readonly { readonly value: HeaderPattern; readonly label: string }[] = [
  { value: "back", label: "A. Back and Title" },
  { value: "history", label: "B. Back and Forward" },
  { value: "path", label: "C. Path" },
  { value: "parent", label: "D. Back Names the Parent" },
];

/** The page's large title starts this far under the header, in points (pageHeading.tsx). */
const HEADING_TOP = 12;

/** The buttons at the end of the header in the toolbar: examples, they do nothing. */
const ACTIONS: readonly HeaderAction[] = [
  { id: "help", label: t`Help`, icon: circleQuestionMark },
  { id: "more", label: t`More`, icon: ellipsis },
];

const SECTIONS: SidebarSection[] = [
  { id: "areas", items: AREAS.map((a) => ({ id: a.id, label: a.title, icon: a.icon })) },
];

//
// Props.
//

interface NavigationWindowProps {
  readonly pattern: HeaderPattern;
  /** The header's look (headerLook.ts) and the window's shape around it (windowShape.ts). */
  readonly preview: HeaderPreview;
  /** The window's row in the database: two windows with one id show one place. */
  readonly windowId: string;
  /** Where a window with no row yet starts. */
  readonly start: PagePath;
  readonly width: number;
  readonly height: number;
  /** The first page opens scrolled to its end, to show the header over content. */
  readonly isInitiallyAtEnd?: boolean;
  readonly testID: string;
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
`;

// The toolbar's stretch over the sidebar, as Messages has its New Message button (T153, T163): a row
// drawn up over the bar (a negative top margin of the bar's height, set in the component), its
// button centered on the lights' line and its end on the search field's.
const ToolbarRow = tiwi(Row)`
  items-center
  justify-end
  shrink-0
  px-2.5
`;

const SearchBox = tiwi.view`
  shrink-0
  px-2.5
  pb-3
`;

// The content's column, drawn over the bar's place (a negative top margin of the bar's height,
// set in the component) so that the card starts at the toolbar inset below the window's top, or at the
// top itself with no panel (its top padding, set there too).
const FullHeight = tiwi.view`
  flex
  flex-col
  grow
  min-w-0
`;

const PageScroll = tiwi.scroll`
  grow
  min-h-0
  w-full
`;

//
// Component.
//

export const NavigationWindow: FC<NavigationWindowProps> = props => {
  const { pattern, preview, windowId, start, width, height, isInitiallyAtEnd, testID } = props;
  const registry = useCommandRegistry(PAGE_KEYMAP, PAGE_MENUS);
  const place = usePagePlace(windowId, pattern === "history" ? "history" : "parent", start);
  const [query, setQuery] = useState("");
  // The page's own large title has scrolled under the header (only when the look has one).
  const [isTitleUnder, setTitleUnder] = useState(isInitiallyAtEnd === true);
  const [firstPage] = useState(place.path[place.path.length - 1]);
  const results = useMemo(() => searchPages(query), [query]);
  const look = lookInShape(preview);
  const { bar, inset } = shapeMetrics(preview, look);

  const isSearching = query.trim() !== "";
  const page = PAGES[place.path[place.path.length - 1] ?? ""] ?? AREAS[0]!;
  const ancestors = isSearching ? [] : place.path.slice(0, -1).flatMap((id) => (PAGES[id] ? [PAGES[id]] : []));
  const title = isSearching ? t.string`Search` : page.title;
  const isTitleInPage = look.titlePlace === "page" && !isTitleUnder;
  const pageKey = isSearching ? "search" : page.id;
  // Another page starts from its top, its large title in view.
  const [shownKey, setShownKey] = useState(pageKey);
  if (shownKey !== pageKey) {
    setShownKey(pageKey);
    setTitleUnder(false);
  }
  const open = (id: string) => {
    setQuery("");
    place.show(pathOf(id));
  };
  const back = () => {
    if (isSearching) {
      setQuery("");
    } else {
      place.back();
    }
  };

  const isInToolbar = preview.shape === "toolbar";
  const isSearchInToolbar = isInToolbar && preview.toolbar.searchAt === "toolbar";
  const parentTitle = ancestors[ancestors.length - 1]?.title;
  // An example of a toolbar's button, to line the header up with: it does nothing.
  const sidebarButton = <IconButton icon={panelLeftClose} label={t`Hide Sidebar`} size="large" testID={`${testID}-toolbar-button`} />;
  const header = isInToolbar ? (
    <ToolbarHeader look={look} toolbar={preview.toolbar} title={title} isTitleInPage={isTitleInPage} leading={sidebarButton}
      way={pattern === "history" ? <HistoryButtons look={look} testID={`${testID}-header`} />
        : pattern === "back" ? <BackButton look={look} testID={`${testID}-header-back`} />
        : parentTitle === undefined ? null : <ParentButton look={look} parentTitle={parentTitle} isInToolbar testID={`${testID}-header-back`} />}
      actions={preview.toolbar.hasActions ? ACTIONS : []}
      search={isSearchInToolbar ? { label: t.string`Search Settings`, placeholder: t.string`Search`, value: query, onChange: setQuery } : undefined}
      testID={`${testID}-header`} />
  ) : pattern === "back" ? (
    <BackHeader look={look} title={title} isTitleInPage={isTitleInPage} testID={`${testID}-header`} />
  ) : pattern === "history" ? (
    <HistoryHeader look={look} title={title} isTitleInPage={isTitleInPage} testID={`${testID}-header`} />
  ) : pattern === "path" ? (
    <PathHeader look={look} ancestors={ancestors} title={title} isTitleInPage={isTitleInPage} testID={`${testID}-header`} onAncestor={(depth) => place.show(place.path.slice(0, depth + 1))} />
  ) : (
    <ParentHeader look={look} parentTitle={parentTitle} title={title} isTitleInPage={isTitleInPage} testID={`${testID}-header`} />
  );

  return (
    <CommandWindow registry={registry}>
      <PageCommands canGoBack={isSearching || place.canGoBack} canGoForward={!isSearching && place.canGoForward} onBack={back} onForward={place.forward} />
      <WindowFrame title={t`Settings`} width={width} height={height} toolbar={isInToolbar ? header : <view role="none" />} layout="unified" barPreview={bar} chromePreview={preview.shape === "full" ? "no-card" : undefined} testID={testID}>
        <Body role="none">
          <SidePane role="none">
            {isInToolbar ? null : <ToolbarRow role="none" style={{ mt: -bar.height, h: bar.height }}>{sidebarButton}</ToolbarRow>}
            {isSearchInToolbar ? null : (
              <SearchBox role="none">
                <SearchField value={query} label={t`Search Settings`} placeholder={t`Search`} size="large" testID={`${testID}-search`} onChange={setQuery} />
              </SearchBox>
            )}
            <Sidebar label={t`Areas`} sections={SECTIONS} selected={isSearching ? null : place.path[0] ?? null} testID={`${testID}-areas`}
              onSelect={(id) => { setQuery(""); place.show([id]); }} />
          </SidePane>
          <FullHeight role="none" style={{ mt: isInToolbar ? 0 : -bar.height, pt: inset }}>
            <WindowContent testID={`${testID}-content`}>
              <PageScroll key={pageKey} role="none" initialScroll={isInitiallyAtEnd && page.id === firstPage ? "end" : undefined}
                style={contentInShape(preview, look)} testID={`${testID}-scroll`} onScroll={({ y }) => setTitleUnder(y > HEADING_TOP + titleText(look.titleSize, look.titleWeight).lh)}>
                {look.titlePlace === "page" ? <PageHeading look={look} title={title} testID={`${testID}-heading`} /> : null}
                {isSearching ? (
                  <SearchResults results={results} testID={`${testID}-results`} onOpen={open} />
                ) : (
                  <PageBody page={page} testID={`${testID}-page`} onOpen={open} />
                )}
              </PageScroll>
              {isInToolbar ? null : header}
            </WindowContent>
          </FullHeight>
        </Body>
      </WindowFrame>
    </CommandWindow>
  );
};
