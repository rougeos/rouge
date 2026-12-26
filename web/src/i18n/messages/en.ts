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
} as const

export type MessageKey = keyof typeof EN_MESSAGES
export type Messages = Record<MessageKey, string>
