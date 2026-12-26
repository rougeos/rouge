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
  'nav.help': 'Start-up help',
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

  'help.eyebrow': 'Start-up help',
  'help.meta.description':
    'Recovery steps for a {brand} computer that could not start or whose installation did not finish.',

  'help.form.label': 'Code shown on screen',
  'help.form.hint': 'Enter the code from the bottom of the screen, such as A-1.20261224.2900 or E.',
  'help.form.placeholder': 'A-1.20261224.2900',
  'help.form.submit': 'Look up code',
  'help.form.clear': 'Clear code',
  'help.form.otherHeading': 'Check another code',

  'help.summary.codeLabel': 'Code',
  'help.summary.versionLabel': 'System version',
  'help.summary.screenLabel': 'Screen shown',
  'help.summary.screen.cannotStart': 'This computer could not start.',
  'help.summary.screen.installation': 'The installation did not finish.',

  'help.reassurance.nothingDeleted': 'Nothing has been deleted.',
  'help.reassurance.detail':
    'Your files and settings remain on the disk. Failed starts do not erase your data.',

  'help.code.a.title': 'This computer could not start',
  'help.code.a.lead':
    'Every installed version ran out of tries, so the computer stopped to wait for you.',
  'help.code.a.whatHappenedTitle': 'What happened',
  'help.code.a.whatHappenedBody':
    'The system tried starting several times and could not finish. No specific error was recorded before it stopped, which most often happens after a system update.',

  'help.code.general.title': 'This computer could not finish starting',
  'help.code.general.lead':
    'The computer tried starting several times and stopped to wait for you.',
  'help.code.general.whatHappenedTitle': 'What happened',
  'help.code.general.whatHappenedBody':
    'Start-up stopped before the desktop could open. You can return to the previous system version from the menu on screen without losing your files.',

  'help.code.e.title': 'The installation did not finish',
  'help.code.e.lead':
    'This computer has no system on it yet. You can run the installer again using the USB stick.',
  'help.code.e.whatHappenedTitle': 'What happened',
  'help.code.e.whatHappenedBody':
    'Installation stopped before the new system was complete. What was on the chosen disk before may already be erased. You can install again on the same disk; you do not need to format it first.',

  'help.steps.title': 'What to do on your computer',
  'help.steps.keyboardHint': 'Use the arrow keys to highlight a choice, then press Enter.',
  'help.steps.cannotStart.step1.action': 'Try the earlier version',
  'help.steps.cannotStart.step1.detail':
    'Start with this if it appears in the menu. It boots the previous working version of the system while keeping your files intact. If only one version is installed, this option will not be listed.',
  'help.steps.cannotStart.step2.action': 'Try again',
  'help.steps.cannotStart.step2.detail':
    'Starts the newest installed version one more time. Choose this if the failure happened after a sudden power loss or if no earlier version is listed.',
  'help.steps.cannotStart.step3.action': 'Turn off',
  'help.steps.cannotStart.step3.detail':
    'Powers off the computer safely. The screen also turns the computer off automatically after 5 minutes without a key press.',

  'help.steps.installation.step1.action': 'Plug the installation USB stick back in',
  'help.steps.installation.step1.detail':
    'Connect the USB stick you used to install {brand} before restarting.',
  'help.steps.installation.step2.action': 'Restart',
  'help.steps.installation.step2.detail':
    "Highlight Restart and press Enter to start the installer again. It begins from the start and asks you to confirm the disk again. If this screen comes back, the computer started from its own disk again. Leave the USB stick in and choose it in the computer's start-up menu.",
  'help.steps.installation.step3.action': 'Turn off',
  'help.steps.installation.step3.detail':
    'Choose Turn off if you do not have the USB stick with you right now. The computer also turns off automatically after 5 minutes.',

  'help.unknown.title': 'Code not recognized',
  'help.unknown.body':
    '"{code}" does not match a known start-up code. Check for common typos such as 0 and O, a missing hyphen, or extra characters, then try again below.',
  'help.unknown.truncatedNote':
    'The code in the address was longer than expected and was shortened.',
  'help.unknown.generalHeading': 'General recovery steps',

  'help.empty.title': 'Start-up help',
  'help.empty.lead':
    'Enter the code shown at the bottom of your computer screen to see what happened and what to choose next.',
  'help.empty.screensHeading': 'Which screen are you seeing?',
  'help.empty.cannotStartSummary':
    'Nothing has been deleted. Use the arrow keys to select Try the earlier version (if shown) or Try again, then press Enter.',
  'help.empty.cannotStartLink': 'View steps for code A',
  'help.empty.installationSummary':
    'This computer has no system on it yet. Plug in the installation USB stick, highlight Restart, and press Enter to install again.',
  'help.empty.installationLink': 'View steps for code E',

  'help.moreHelp.title': 'If the computer still will not start',
  'help.moreHelp.withCode':
    'Write down the code {code} before turning the computer off. Include it when you ask for help or open an issue on GitHub.',
  'help.moreHelp.withoutCode':
    'Write down the full code shown at the bottom of the screen before turning the computer off. Include it when you ask for help or open an issue on GitHub.',
  'help.moreHelp.repoLink': 'Open an issue on GitHub',
  'help.moreHelp.guideLink': 'Read the User Guide',

  'help.privacy.note':
    'The QR code only contains the failure code and system version. It includes no serial number or personal information.',

'product.download': 'Download',
  'product.highlights': 'Highlights',
  'product.features': 'Features',
  'product.platform': 'Choose a platform',
  'product.os': '{brand} OS',
  'product.mac': 'macOS',
  'product.windows': 'Windows',
  'product.included': 'Included in {brand} OS',
  'product.source': 'Follow development on GitHub',
  'product.family': 'Explore {brand} OS',
  'product.previous': 'Previous highlight',
  'product.next': 'Next highlight',

  'cosmos.title': 'Tabs with a view.',
  'cosmos.lead': 'A Chromium browser in development for {brand} OS, macOS, and Windows.',
  'cosmos.demo': 'Interactive {product} design preview',
  'cosmos.layout': 'Tab layout',
  'cosmos.sidebar': 'Sidebar Mode',
  'cosmos.top': 'Top Tabs Mode',
  'cosmos.split': 'Split View',
  'cosmos.search': 'Find a tab in this space',
  'cosmos.empty': 'No matching tabs in this space.',
  'cosmos.locationKey': '⌘L',
  'cosmos.commandKey': '⌘K',
  'cosmos.back': 'Previous tab',
  'cosmos.next': 'Next tab',
  'cosmos.spaces': 'Spaces',
  'cosmos.work': 'Work',
  'cosmos.research': 'Research',
  'cosmos.personal': 'Personal',
  'cosmos.pinned': 'Pinned',
  'cosmos.tabs': 'Open tabs',
  'cosmos.preview': 'Design preview. Try a different space or open two tabs in Split View.',

  'cosmos.mountain': 'Dolomites',
  'cosmos.notes': 'Field notes',
  'cosmos.prism': 'Prism Studio',
  'cosmos.code': 'Color library',
  'cosmos.mountain.url': 'traverse.example/dolomites',
  'cosmos.notes.url': 'paper.example/field-notes',
  'cosmos.prism.url': 'prism.example/gallery',
  'cosmos.code.url': 'hue.example/palette',
  'cosmos.journal': 'Traverse',
  'cosmos.issue': 'JOURNAL   /   VOL. 08',
  'cosmos.italy': 'ITALY    ·    46° 37′ N    12° 18′ E',
  'cosmos.cover': 'The last light on the pale mountains.',
  'cosmos.paper': 'Paper',
  'cosmos.notes.date': 'FRIDAY, 18 SEPTEMBER',
  'cosmos.notes.title': 'Chasing the light',
  'cosmos.notes.body': 'We reached the pass just before six. For ten minutes the whole face of the mountain turned pink. Then the clouds closed in.',
  'cosmos.notes.list': 'For tomorrow',
  'cosmos.notes.item1': 'Pack the wide lens',
  'cosmos.notes.item2': 'Catch the first lift',
  'cosmos.notes.item3': 'Send the contact sheet',
  'cosmos.series': 'STUDIES IN GLASS     /     04',
  'cosmos.glass': 'Refraction',
  'cosmos.palette': 'palette.ts',
  'cosmos.code.comment': '// Last light, September',
  'cosmos.code.start': 'export const alpenglow = [',
  'cosmos.code.end': '] as const',
  'cosmos.code.preview': 'Color preview',

  'cosmos.highlights': 'Get the highlights.',
  'cosmos.layout.title': 'Two layouts. One browser.',
  'cosmos.layout.body': 'Move your tabs to the side when the titles get longer than the tabs.',
  'cosmos.spaces.title': 'Give work its own space.',
  'cosmos.spaces.body': 'Keep a separate set of tabs and sign-ins for each part of your day.',
  'cosmos.engine.title': 'Less chrome. Still Chromium.',
  'cosmos.engine.body': 'Chromium draws the page. A slim native toolbar leaves the rest of the window to you.',
  'cosmos.native.title': 'Up to native speed.',
  'cosmos.native.body': 'The same Rust framework draws the controls on {brand} OS, macOS, and Windows.',
  'cosmos.features': 'Open to shortcuts.',
  'cosmos.command.title': 'Command Bar.',
  'cosmos.command.body': 'Press ⌘K and type a few letters of a tab’s title. Hit Return to bring it to the front.',
  'cosmos.command.query': 'dol',
  'cosmos.command.switch': 'Switch to tab',
  'cosmos.command.find': 'Find on page',
  'cosmos.command.new': 'Search the web',
  'cosmos.split.title': 'Split View.',
  'cosmos.split.body': 'Put the draft beside the photo. Check the caption without losing your place.',
  'cosmos.vault.title': 'Separate cookie jars.',
  'cosmos.vault.body': 'Each space keeps its own cookies. Sign in to the same site twice and stay signed in to both accounts.',
  'cosmos.vault.work': 'studio@mail.example',
  'cosmos.vault.home': 'home@mail.example',
  'cosmos.gpu.title': 'A shorter path to the screen.',
  'cosmos.gpu.body': 'Chromium hands the page to the desktop as a texture. Your GPU can put it beside the toolbar without copying every pixel back to the CPU.',

  'cosmos.more': 'And so much more.',
  'cosmos.extensions.title': 'Bring your extensions.',
  'cosmos.extensions.body': 'Chrome Web Store support is planned. We still need to test which extensions work.',
  'cosmos.switch.title': 'Change sides.',
  'cosmos.switch.body': 'Stack tabs vertically for a long reading list. Put them back on top for a wider page.',
  'cosmos.privacy.title': 'Keep it local.',
  'cosmos.privacy.body': 'Our goal is zero browser telemetry. We’re planning sync without ad tracking.',
  'cosmos.keyboard.title': 'Stay on the keys.',
  'cosmos.keyboard.body': 'Press ⌘L to jump to the address bar. Start typing to find an open tab.',
  'cosmos.profile.title': 'Two hats. Two profiles.',
  'cosmos.profile.body': 'Give each space its own profile. Your work inbox can take the weekend off.',
  'cosmos.source.title': 'View source.',
  'cosmos.source.body': 'The browser shell will use the {license} license. You’ll be able to read the code and build your own version.',

  'cosmos.download': 'Get {product}.',
  'cosmos.status': '{product} is in early development. There’s no public download yet.',
  'cosmos.os.note': 'Planned for inclusion in {brand} OS on x86_64 and aarch64.',
  'cosmos.mac.note': 'A standalone Mac app is planned. Supported chips and macOS versions are still open.',
  'cosmos.windows.note': 'A standalone Windows app is planned. Processor and Windows requirements are still open.',
  'cosmos.family': 'Built for {brand}.',
  'cosmos.home': 'Right at home on Mac and Windows.',
  'cosmos.decision': 'Why Chromium?',

  'notFound.eyebrow': '404',
  'notFound.title': 'Page not found',
  'notFound.description': 'The page you requested does not exist on {brand}.',
  'notFound.backHome': 'Back to Overview',
} as const

export type MessageKey = keyof typeof EN_MESSAGES
export type Messages = Record<MessageKey, string>
