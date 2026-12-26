export const EN_MESSAGES = {
  'meta.pageTitle': '{section} — {brand}',
  'brand.tagline': 'An immutable Linux operating system built for speed, reliability, and agents.',
  'brand.description':
    'Immutable from-source base, reproducible cloud builds, a Rust desktop environment, containerized apps and dev environments, and first-class agent workspaces.',
  'brand.statusLabel': 'Early development',

  'shell.skipToContent': 'Skip to content',
  'shell.primaryNav': 'Primary navigation',
  'shell.mobileNav': 'Mobile navigation',
  'shell.openMenu': 'Open navigation menu',
  'shell.closeMenu': 'Close navigation menu',
  'shell.appearanceGroup': 'Appearance',
  'shell.appearance.system': 'System',
  'shell.appearance.light': 'Light',
  'shell.appearance.dark': 'Dark',

  'nav.overview': 'Overview',
  'nav.guide': 'User Guide',
  'nav.rfds': 'RFDs',
  'nav.cosmos': 'Cosmos',
  'nav.github': 'GitHub',

  'footer.heading.product': 'Product',
  'footer.heading.architecture': 'Architecture',
  'footer.heading.project': 'Project',
  'footer.link.vision': 'Vision',
  'footer.link.health': 'Service health',
  'footer.statusNote': 'Open-source operating system in active development.',

  'home.cta.guide': 'Read the User Guide',
  'home.cta.rfds': 'Browse RFDs',
  'home.cta.github': 'View source on GitHub',

  'home.highlights.eyebrow': 'Core architecture',
  'home.highlights.title': 'Built from the ground up for clarity and control.',
  'home.highlights.card1.eyebrow': 'Base system',
  'home.highlights.card1.title': 'Immutable and reproducible',
  'home.highlights.card1.description':
    'Built from source with pinned inputs, verified on disk, and delivered as an atomic image you can roll back cleanly.',
  'home.highlights.card2.eyebrow': 'Desktop',
  'home.highlights.card2.title': 'A calm Rust desktop',
  'home.highlights.card2.description':
    'A native Wayland desktop and app framework tuned for instant responsiveness, crisp typography, and quiet craft.',
  'home.highlights.card3.eyebrow': 'Workspaces',
  'home.highlights.card3.title': 'First-class agent environments',
  'home.highlights.card3.description':
    'Isolated agent desktops and containerized dev environments backed by continuous filesystem snapshots.',

  'home.principles.title': 'Designed as one system',
  'home.principles.description':
    'Every layer — from the verified base image to the desktop shell and home folder layout — follows a small set of clear rules.',
  'home.principles.item1.title': 'Three folders in home',
  'home.principles.item1.meta': 'Layout',
  'home.principles.item1.description':
    'User files, per-app storage, and system configuration stay strictly separated so nothing scatters across your disk.',
  'home.principles.item2.title': 'Sleep and power first',
  'home.principles.item2.meta': 'D119',
  'home.principles.item2.description':
    'Close the lid, lose minimal battery, and wake immediately with windows and work intact.',
  'home.principles.item3.title': 'Sandboxed apps and containers',
  'home.principles.item3.meta': 'D413',
  'home.principles.item3.description':
    'Applications run inside clear permission boundaries while developer toolchains live in reproducible containers.',

  'guide.eyebrow': 'Documentation',
  'guide.title': 'User Guide',
  'guide.description':
    'How {brand} organizes your files, updates safely, isolates apps, and makes agent work reversible. Detailed chapters are being written as each subsystem settles.',
  'guide.section.title': 'Planned chapters',
  'guide.card1.eyebrow': 'Chapter 01',
  'guide.card1.title': 'Your three folders',
  'guide.card1.description':
    'How user files, app data, and system settings stay separated so resetting or moving machines is predictable.',
  'guide.card2.eyebrow': 'Chapter 02',
  'guide.card2.title': 'Updates and rollback',
  'guide.card2.description':
    'How atomic image updates apply in the background and how to return to the previous system image on any boot.',
  'guide.card3.eyebrow': 'Chapter 03',
  'guide.card3.title': 'Snapshots and backup',
  'guide.card3.description':
    'Continuous local snapshots for undoing mistakes and automatic off-machine backups built into the system.',
  'guide.card4.eyebrow': 'Chapter 04',
  'guide.card4.title': 'Containers and agent workspaces',
  'guide.card4.description':
    'Running isolated development environments and giving agents supervised access to your files without exposing system config.',

  'rfds.eyebrow': 'Architecture records',
  'rfds.title': 'RFDs',
  'rfds.description':
    'Every core architectural decision in {brand} is recorded in git with its context, options considered, and accepted trade-offs.',
  'rfds.cta.repo': 'View source on GitHub',
  'rfds.stats.total': '{count} records',
  'rfds.stats.decided': '{count} decided',
  'rfds.stats.refined': '{count} refined',
  'rfds.stats.superseded': '{count} superseded',
  'rfds.status.all': 'All',
  'rfds.status.decided': 'Decided',
  'rfds.status.refined': 'Refined',
  'rfds.status.superseded': 'Superseded',
  'rfds.status.reversed': 'Reversed',
  'rfds.filter.searchLabel': 'Search decision records',
  'rfds.filter.searchPlaceholder': 'Search by ID, title, or topic (e.g. D18, Flatpak, sleep)…',
  'rfds.filter.clearSearch': 'Clear search',
  'rfds.filter.statusGroup': 'Filter by status',
  'rfds.filter.categoryLabel': 'Filter by area',
  'rfds.filter.allCategories': 'All areas',
  'rfds.filter.resultsCount': 'Showing {shown} of {total} records',
  'rfds.filter.reset': 'Reset filters',
  'rfds.empty.title': 'No matching records',
  'rfds.empty.description': 'No decision records match your current search or filters.',
  'rfds.detail.back': 'All RFDs',
  'rfds.detail.source': 'View source on GitHub',
  'rfds.detail.metaLabel': 'Decision record metadata',
  'rfds.detail.status': 'Status',
  'rfds.detail.date': 'Date',
  'rfds.detail.decidedBy': 'Decided by',
  'rfds.detail.category': 'Area',
  'rfds.detail.supersedes': 'Supersedes',
  'rfds.detail.supersededBy': 'Superseded by',
  'rfds.detail.refines': 'Refines',
  'rfds.detail.refinedBy': 'Refined by',
  'rfds.detail.specs': 'Related specs',
  'rfds.detail.supersededNotice': 'This decision has been superseded by a newer record.',
  'rfds.detail.previous': 'Previous RFD',
  'rfds.detail.next': 'Next RFD',
  'rfds.detail.paginationNav': 'Adjacent decision records',
  'rfds.notFound.eyebrow': '404',
  'rfds.notFound.title': 'Decision record not found',
  'rfds.notFound.description': 'No architecture decision record matches "{id}" in {brand}.',
  'rfds.notFound.backToArchive': 'Browse all RFDs',

  'notFound.eyebrow': '404',
  'notFound.title': 'Page not found',
  'notFound.description': 'The page you requested does not exist on {brand}.',
  'notFound.backHome': 'Back to Overview',

  'product.shell.breadcrumbLabel': 'Product family',
  'product.shell.productNav': '{product} navigation',
  'product.shell.mobileNav': '{product} mobile navigation',
  'product.shell.backToOs': 'Explore {brand} OS',
  'product.shell.footerHeading.family': '{brand} OS',
  'product.shell.footerHeading.architecture': 'Architecture',
  'product.shell.footer.osHome': '{brand} OS overview',
  'product.shell.footer.guide': 'User Guide',
  'product.shell.footer.rfds': 'All RFDs',
  'product.shell.footer.github': 'Source on GitHub',
  'product.shell.footer.byline': '{product} by {brand}',

  'product.download.eyebrow': 'Download · {product}',
  'product.download.title': 'Coming to a window near you.',
  'product.download.lead':
    '{product} is in active development. Pick a platform below to check build targets and follow release progress.',
  'product.download.platformListLabel': 'Select a platform',
  'product.download.cta.github': 'Follow progress on GitHub',
  'product.download.cta.exploreOs': 'Explore {brand} OS',
  'product.download.cta.rfd': 'Read {rfd}',
  'product.download.requirementsLabel': 'Target platform',

  'product.cosmos.name': 'Cosmos',
  'product.cosmos.metaDescription':
    'A Chromium browser with a native Rust interface, vertical sidebar or top tabs, and standalone builds for macOS, Windows, Linux, and {brand} OS.',
  'product.cosmos.nav.overview': 'Overview',
  'product.cosmos.nav.layouts': 'Layouts',
  'product.cosmos.nav.features': 'Features',
  'product.cosmos.nav.download': 'Download',
  'product.cosmos.footer.summary':
    'Cosmos is built by {brand}. It ships standalone for macOS, Windows, and Linux, and comes included with {brand} OS.',
  'product.cosmos.footer.statusNote': 'Standalone browser in active development.',
  'product.cosmos.footer.rfdLink': 'D69: Chromium web view & browser',
  'product.cosmos.footer.standaloneRfdLink': 'D544: Standalone apps',

  'product.cosmos.hero.eyebrow': 'Browser by {brand} · In development',
  'product.cosmos.hero.title': 'Chromium for the web. Native everywhere else.',
  'product.cosmos.hero.lead':
    'Cosmos pairs the Chromium engine with our Rust UI framework. Run a vertical workspace sidebar or classic top tabs, keep your extensions and DevTools, and pick up where you left off after a restart.',
  'product.cosmos.hero.ctaDownload': 'Check platform status',
  'product.cosmos.hero.ctaLayouts': 'Compare layouts',
  'product.cosmos.hero.ctaOs': 'Included in {brand} OS',

  'product.cosmos.layouts.eyebrow': 'Two layouts',
  'product.cosmos.layouts.title': 'Pick a side. Or the top.',
  'product.cosmos.layouts.description':
    'Some people sort a week of research into pinned spaces down the side. Others prefer a single row of tabs across the top. Cosmos supports both natively, and you can switch anytime.',
  'product.cosmos.layouts.tabsLabel': 'Browser layout preview',
  'product.cosmos.layouts.sidebar.label': 'Sidebar layout',
  'product.cosmos.layouts.sidebar.caption':
    'Pinned sites, grouped spaces, and a collapsible sidebar that leaves full vertical height for the page.',
  'product.cosmos.layouts.topTabs.label': 'Top tabs',
  'product.cosmos.layouts.topTabs.caption':
    'A horizontal tab strip with a compact address bar and familiar keyboard shortcuts.',

  'product.cosmos.preview.spaceWork': 'Work',
  'product.cosmos.preview.spacePersonal': 'Personal',
  'product.cosmos.preview.pinnedLabel': 'Pinned',
  'product.cosmos.preview.tabsLabel': 'Today',
  'product.cosmos.preview.tab1': 'D69 · Web View',
  'product.cosmos.preview.tab2': 'Design Tokens',
  'product.cosmos.preview.tab3': 'Release Notes',
  'product.cosmos.preview.url': 'example.org/docs/web-view',
  'product.cosmos.preview.docEyebrow': 'GPU texture compositing',
  'product.cosmos.preview.docHeading':
    'Pages render off-screen in Chromium and composite straight into the native scene.',
  'product.cosmos.preview.docBody':
    'Rounded corners, overlays, and window resizing run in our Rust renderer while web pages keep full Chromium standards support.',
  'product.cosmos.preview.modeBadgeSidebar': 'Vertical sidebar',
  'product.cosmos.preview.modeBadgeTop': 'Top tab strip',

  'product.cosmos.highlights.eyebrow': 'Under the hood',
  'product.cosmos.highlights.title': 'Web standards. Native manners.',
  'product.cosmos.highlights.card1.eyebrow': 'Rendering',
  'product.cosmos.highlights.card1.title': 'Chromium pages inside a native Rust window',
  'product.cosmos.highlights.card1.description':
    'Chromium draws each page off-screen and passes the frame as a GPU texture to our native renderer. Tab strips, menus, and window transitions stay native.',
  'product.cosmos.highlights.card2.eyebrow': 'Extensions & DevTools',
  'product.cosmos.highlights.card2.title': 'Keep the tools you rely on',
  'product.cosmos.highlights.card2.description':
    'Cosmos embeds Chromium directly so Chrome extensions and Chrome DevTools work as expected, including password managers and content blockers.',
  'product.cosmos.highlights.card3.eyebrow': 'Resume',
  'product.cosmos.highlights.card3.title': 'Same tabs. Next morning.',
  'product.cosmos.highlights.card3.description':
    'Windows, open tabs, and panel sizes save as you work. Restart your machine and your workspace comes back intact.',
  'product.cosmos.highlights.card4.eyebrow': 'Focus',
  'product.cosmos.highlights.card4.title': 'Just a browser. Imagine that.',
  'product.cosmos.highlights.card4.description':
    'We write the profile manager, download shelf, and sync layer ourselves. Open a window and you get a browser, with nothing bolted on.',

  'product.cosmos.features.title': 'The rest of the tab.',
  'product.cosmos.features.description':
    'Every core choice lives in our public architecture records (D69 and D544).',
  'product.cosmos.features.item1.title': 'Direct Chromium embedding',
  'product.cosmos.features.item1.meta': 'D69',
  'product.cosmos.features.item1.description':
    'Embedded at the chrome layer rather than CEF so extensions, DevTools, and off-screen compositing work together.',
  'product.cosmos.features.item2.title': 'First-party profiles',
  'product.cosmos.features.item2.meta': 'Profiles',
  'product.cosmos.features.item2.description':
    'Keep work, personal, and test sessions isolated without running separate browser installations.',
  'product.cosmos.features.item3.title': 'Native download interface',
  'product.cosmos.features.item3.meta': 'Downloads',
  'product.cosmos.features.item3.description':
    'Chromium handles the network transfer while our own UI tracks progress and opens finished files.',
  'product.cosmos.features.item4.title': 'Sync under your control',
  'product.cosmos.features.item4.meta': 'D149',
  'product.cosmos.features.item4.description':
    'Bookmark and workspace sync built around our own sync service, with a self-hosted option planned.',
  'product.cosmos.features.item5.title': 'Streaming media support',
  'product.cosmos.features.item5.meta': 'D145',
  'product.cosmos.features.item5.description':
    'Planned around protected media playback as we work through platform signing requirements.',
  'product.cosmos.features.item6.title': 'One codebase across OSes',
  'product.cosmos.features.item6.meta': 'D544',
  'product.cosmos.features.item6.description':
    'The same native app framework powers Cosmos on {brand} OS, macOS, Windows, and Linux.',

  'product.cosmos.platform.macos.label': 'macOS',
  'product.cosmos.platform.macos.badge': 'In development',
  'product.cosmos.platform.macos.summary':
    'Standalone macOS app combining our native Rust renderer with an embedded Chromium engine.',
  'product.cosmos.platform.macos.requirements': 'macOS · Apple Silicon (arm64)',
  'product.cosmos.platform.macos.note':
    'Signed downloads will publish here once the first preview builds are ready.',

  'product.cosmos.platform.windows.label': 'Windows',
  'product.cosmos.platform.windows.badge': 'In development',
  'product.cosmos.platform.windows.summary':
    'Native Windows build sharing the same off-screen Chromium texture pipeline as macOS and {brand} OS.',
  'product.cosmos.platform.windows.requirements': 'Windows 11 · x86_64 & arm64',
  'product.cosmos.platform.windows.note':
    'Windows installers will appear here alongside our shared web view milestones.',

  'product.cosmos.platform.linux.label': 'Linux',
  'product.cosmos.platform.linux.badge': 'In development',
  'product.cosmos.platform.linux.summary':
    'Standalone Linux package for desktop distributions outside {brand} OS.',
  'product.cosmos.platform.linux.requirements': 'Linux Wayland · x86_64 & aarch64',
  'product.cosmos.platform.linux.note':
    'Standalone packaging and independent engine updates are in progress.',

  'product.cosmos.platform.os.label': '{brand} OS',
  'product.cosmos.platform.os.badge': 'Included',
  'product.cosmos.platform.os.summary':
    'Cosmos ships preinstalled on {brand} OS and shares the system Chromium runtime so the engine is only stored once.',
  'product.cosmos.platform.os.requirements': '{brand} OS · x86_64 & aarch64',
  'product.cosmos.platform.os.note':
    'No separate download required. Cosmos arrives with the desktop and updates with your system apps.',
} as const

export type MessageKey = keyof typeof EN_MESSAGES
export type Messages = Record<MessageKey, string>
