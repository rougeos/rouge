import { EN_AUDIENCE } from './enAudience'

export const EN_MESSAGES = {
  ...EN_AUDIENCE,
  'meta.pageTitle': '{section} — {brand}',
  'brand.description':
    'Immutable from-source base, reproducible cloud builds, a Rust desktop environment, containerized apps and dev environments, and first-class agent workspaces.',
  'brand.statusLabel': 'Early development',

  'shell.skipToContent': 'Skip to content',
  'shell.primaryNav': 'Primary navigation',
  'shell.mobileNav': 'Mobile navigation',
  'shell.openMenu': 'Open navigation menu',
  'shell.closeMenu': 'Close navigation menu',
  'shell.appearanceCycle': 'Appearance is {current}. Switch to {next}',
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

  'home.title': '{brand} OS: Pick up mid-sentence.',
  'home.description':
    'An independent, open-source Linux desktop that keeps your place, looks after your files, and leaves the last word to you.',
  'home.replay': 'Replay',
  'home.deny': 'Don’t Allow',
  'home.allow': 'Allow',

  'home.hero.eyebrow': '{brand} OS · The independent, open-source desktop',
  'home.hero.title': 'Pick up mid-sentence.',
  'home.hero.lead':
    'Close the lid on Friday, open it on Monday, and {brand} OS has your windows, your page, and your blinking cursor right where you left them.',
  'home.hero.guide': 'Explore the Guide',
  'home.hero.decisions': 'Read the decisions',
  'home.hero.status': 'In early development, out in the open.',
  'home.hero.letter': 'A half-written letter.',
  'home.hero.body': 'Dear Nora, I’ve been meaning to',
  'home.hero.draft': 'Draft',
  'home.hero.to': 'To',
  'home.hero.name': 'Nora',
  'home.hero.friday': 'Friday, 5:58 PM',
  'home.hero.monday': 'Monday, 9:02 AM',
  'home.hero.friClock': 'Fri 5:58 PM',
  'home.hero.monClock': 'Mon 9:02 AM',
  'home.hero.time': 'Day and time',
  'home.hero.mail': 'Mail',
  'home.hero.files': 'Files showing the Home folder',

  'home.rules.eyebrow': 'Five ground rules',
  'home.rules.title': 'The last word is yours.',
  'home.rules.lead':
    'Software asks for a lot in a day. The whole screen. The microphone. A place in your morning. {brand} has five ground rules about who decides, and four ordinary moments show them at work.',
  'home.rules.prompt': 'Pick a moment.',
  'home.rules.closing':
    'Rule five holds up the other four: the desktop comes first. Even if an app stalls or slows down, {brand} stays responsive and takes priority.',

  'home.film.title': 'The film freezes',
  'home.film.body':
    'Forty minutes in, the detective opens the cellar door and stays there. The film has frozen, and it’s covering the whole screen. You ask for your desktop and you get it, with the film set aside in its own window. Close it, open it again, and find out what’s in the cellar.',
  'home.film.dialog': 'Film isn’t responding.',
  'home.film.label': 'Rule one',
  'home.film.rule': 'There’s always a way out.',

  'home.call.title': 'The call wants your microphone',
  'home.call.body':
    'Your sister rings from a station platform. The call asks for your microphone, you say yes, and a small light comes on in the menu bar. You go full screen to see the baby properly. The light comes too. It stays on for as long as the call can hear you, and goes out when you hang up.',
  'home.call.dialog': 'Call is using your microphone.',
  'home.call.label': 'Rule two',
  'home.call.rule': 'If it’s listening, you can see it.',

  'home.drive.title': 'The drive won’t let go',
  'home.drive.body':
    'The taxi’s outside, and you need the drive with the wedding slides on it. It won’t eject, and {brand} tells you why: Slides still has “Best man, final, FINAL” open. Save it, close it, take the drive, go.',
  'home.drive.dialog': 'Slides is still using this drive.',
  'home.drive.label': 'Rule three',
  'home.drive.rule': 'Every “no” comes with a reason.',

  'home.recipes.title': 'The new app wants your mornings',
  'home.recipes.body':
    'On Tuesday you install a recipe app. It asks to open whenever you sign in, and you say yes, because you’re an optimist. From then on it sits in the menu bar where you can see it. When you’ve made your last risotto, one click sends it home.',
  'home.recipes.dialog': 'Recipes wants to start when you sign in.',
  'home.recipes.label': 'Rule four',
  'home.recipes.rule': 'If it starts itself, it shows itself.',

  'home.scene.wait': 'Wait',
  'home.scene.close': 'Close Film',
  'home.scene.cellar': 'A detective in a dark coat opening a cellar door.',
  'home.scene.call': 'Your sister · 04:18',
  'home.scene.platform': 'Your sister and the baby smiling on a station platform.',
  'home.scene.off': 'Turn Off',
  'home.scene.slides': 'Slides',
  'home.scene.drive': 'Wedding',
  'home.scene.deck': 'Best man, final, FINAL',
  'home.scene.show': 'Show Slides',
  'home.scene.recipes': 'Recipes',
  'home.scene.risotto': 'Mushroom risotto',
  'home.scene.servings': 'Serves 4 · 40 min',
  'home.scene.rice': 'Arborio rice',
  'home.scene.mushrooms': 'Cremini mushrooms',
  'home.scene.stock': 'Vegetable stock',
  'home.scene.files': 'Files',
  'home.scene.clock': '8:52 AM',
  'home.scene.home': 'Home',

  'home.agents.eyebrow': 'Agents and Rewind',
  'home.agents.title': 'On second thought.',
  'home.agents.lead':
    'It’s Sunday evening. There are 214 photos in the folder from the lake, and they aren’t going to sort themselves.',
  'home.agents.ask': 'Ask away.',
  'home.agents.request':
    'So you ask an Agent, the assistant that comes with {brand}. It wants to use Files, and it checks with you first. You say yes to Files, and Files is what it gets. Your mail stays closed. A small light in the menu bar tells you it’s working.',
  'home.agents.task': 'Tidy the lake photos. Duplicates together, blurry ones in Archive.',
  'home.agents.consent': 'Let this Agent use Files?',
  'home.agents.hold': 'Hold it there.',
  'home.agents.progress':
    'It’s doing well. Duplicates in one pile, sunsets in another, blurry shots off to Archive. Then one of the blurry ones catches your eye. You tap Space, and Peek shows it to you full size, no app to open. It’s Grandpa, mid-laugh, a little out of focus, the best picture of the weekend.',
  'home.agents.halt': 'You press Stop. It stops.',
  'home.agents.counter': 'Tidying Lake Weekend, {count} of 214',
  'home.agents.stop': 'Stop',
  'home.agents.rewind': 'Fifteen minutes ago.',
  'home.agents.restore':
    'Rewind keeps a copy of your files every 15 minutes, right there on your computer. Slide back to 6:45, find Grandpa, and bring back that one photo. The rest of the tidying stays done.',
  'home.agents.bringBack': 'Bring Back This Photo',
  'home.agents.agent': 'Agent',
  'home.agents.startTime': '6:47 PM',
  'home.agents.sortTime': '6:58 PM',
  'home.agents.endTime': '7:00 PM',

  'home.lake.folder': 'Lake Weekend',
  'home.lake.count': '{count} items',
  'home.lake.name': 'Name',
  'home.lake.size': 'Size',
  'home.lake.date': 'Date modified',
  'home.lake.archive': 'Archive',
  'home.lake.duplicates': 'Duplicates',
  'home.lake.sunsets': 'Sunsets',
  'home.lake.moved': 'Moved to Archive',
  'home.lake.peek': 'Peek',
  'home.lake.space': 'Space',
  'home.lake.photo': 'Grandpa_laughing.jpg',
  'home.lake.description': 'Grandpa laughing on the dock beside a rowboat, a little out of focus.',
  'home.lake.today': 'Today, {time} PM',
  'home.lake.now': 'Now',
  'home.lake.time': 'Rewind time',
  'home.lake.six': '6:00',
  'home.lake.quarter': '6:15',
  'home.lake.half': '6:30',
  'home.lake.past': '6:45',
  'home.lake.restored': 'Restored',
  'home.lake.fileSize': '{size} MB',
  'home.lake.taken': 'Saturday, 5:36 PM',
  'home.lake.missing': 'In Archive',
  'home.lake.search': 'Search',
  'home.lake.favorites': 'Favorites',
  'home.lake.pictures': 'Pictures',
  'home.lake.downloads': 'Downloads',
  'home.lake.documents': 'Documents',
  'home.lake.desktop': 'Desktop',

  'home.folders.eyebrow': 'Files, backups, and updates',
  'home.folders.title': 'A place for everything.',
  'home.folders.lead':
    'Everything you’d miss lives in three folders with plain names. user/ is yours: the letters, the photos, the novel. apps/ belongs to your apps and what they store. config/ remembers how you like things.',
  'home.folders.goodbye': 'Goodbyes, made simple.',
  'home.folders.remove':
    'In March you download a budgeting app. In May you admit the truth. Remove it, and {brand} asks one question: keep its data, or let that go too? Your own files stay put either way, and the spreadsheet you’ve trusted since 2014 is back on duty.',
  'home.folders.budget': 'Budget',
  'home.folders.data': 'Budget data',
  'home.folders.question': 'Remove Budget?',
  'home.folders.cancel': 'Cancel',
  'home.folders.keep': 'Keep Its Data',
  'home.folders.erase': 'Remove Its Data',
  'home.folders.note': 'Your files in user/ stay as they are.',
  'home.folders.coffee': 'Coffee happens.',
  'home.folders.backup':
    'There’s a USB drive in the kitchen drawer. Plug it in, tell Rewind it’s for backups, and the setup is over. If you’d rather use the cloud, pick storage you already have. Every backup is encrypted and kept in an open format you control. So when the mug finally goes over, the keyboard is all you have to mourn.',
  'home.folders.drive': 'Kitchen Drawer USB',
  'home.folders.rewind': 'Rewind',
  'home.folders.encryption': 'Encrypted',
  'home.folders.format': 'Open format',
  'home.folders.prompt': 'Use this drive for Rewind backups?',
  'home.folders.later': 'Not Now',
  'home.folders.use': 'Use This Drive',
  'home.folders.complete': 'Last backup · Just now',
  'home.folders.waiting': 'Waiting in the wings.',
  'home.folders.updates':
    'Updates download quietly and settle beside the system you’re using. Restart when it suits you, and the new version walks on.',
  'home.folders.understudy':
    'Now it’s 8:52, you present at nine, and last night’s update won’t start. The understudy knows the part. Yesterday’s working version takes over automatically, and your slides are right where you saved them.',
  'home.folders.keystone':
    'Behind the curtain is Keystone. It keeps the system itself sealed and read-only, accepts only signed updates, and runs each app in its own sandbox.',
  'home.folders.notification': 'The new version didn’t start, so you’re on the last one that worked.',
  'home.folders.ok': 'OK',
  'home.folders.versionA': 'Last night’s update',
  'home.folders.versionB': 'Yesterday’s version',
  'home.folders.failed': 'Didn’t start',
  'home.folders.running': 'Running',

  'home.craft.eyebrow': 'Everyday craft',
  'home.craft.title': 'Built to stay out of the way.',
  'home.craft.lead':
    'The menu bar runs along the top. The Dock is where your hand expects it. The shortcuts are the ones your fingers already know. Call up Launcher, type “tax,” and there’s last spring’s return.',

  'home.craft.sleep.topic': 'Sleep and wake',
  'home.craft.sleep.title': 'Shut means shut.',
  'home.craft.sleep.body':
    'Close the lid at the gate and drop it in your bag. It sleeps through the flight and wakes when you open it, on the page you were reading.',

  'home.craft.displays.topic': 'Displays',
  'home.craft.displays.title': 'Fine print, finely printed.',
  'home.craft.displays.body':
    'Drag a recipe from your laptop to the big screen on your desk. The letters stay sharp on both, right down to the ¼ teaspoon.',

  'home.craft.languages.topic': 'Languages',
  'home.craft.languages.title': 'Right to left, done right.',
  'home.craft.languages.body':
    'Write to your aunt in Arabic and your landlord in English. Set {brand} to a language that reads right to left, and the whole desktop turns around with it.',

  'home.craft.account.topic': 'One account',
  'home.craft.account.title': 'Sign in once.',
  'home.craft.account.body':
    'The dentist writes to you in Mail. The appointment goes in Calendar. The forms open in Cosmos, the browser built alongside {brand}. One account covers all three, while Keyring fills in your passwords and keeps them in sync.',

  'home.craft.sharing.topic': 'Sharing',
  'home.craft.sharing.title': 'Sure, borrow it.',
  'home.craft.sharing.body':
    'A houseguest needs a laptop for the evening. Give them a space of their own, encrypted separately from yours. Their files stay theirs, your files stay yours, and nobody has to hover.',

  'home.craft.source.topic': 'Open source',
  'home.craft.source.title': 'We show our work.',
  'home.craft.source.body':
    'Around midnight, you wonder why {brand} does something the way it does. Look it up. The code is open under the MIT license, and the big engineering decisions are written down in public.',

  'home.closing.eyebrow': 'Come in',
  'home.closing.title': 'Mind the wet paint.',
  'home.closing.lead': '{brand} OS is in early development, and you’re welcome to look around.',
  'home.closing.guide': 'The Guide',
  'home.closing.guideBody': 'Wander the desktop, press the buttons, see what happens.',
  'home.closing.rfds': 'Engineering Decisions',
  'home.closing.rfdsBody': 'For engineers and the incurably curious. What we chose, and why.',
  'home.closing.help': 'Start-up Help',
  'home.closing.helpBody': 'Computer won’t start? Enter the code on its screen and see what to do next.',
  'home.closing.githubBody': 'Read the code. Open an issue. Send a fix.',
  'home.closing.signOff': 'Go whenever you like. We’ll keep your place.',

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

  'help.code.b.title': 'This computer could not start',
  'help.code.b.lead':
    'The system stopped in emergency mode, or a part needed to start failed.',
  'help.code.b.whatHappenedTitle': 'What happened',
  'help.code.b.whatHappenedBody':
    'Start-up stopped because the system entered emergency mode or a required part failed. You can return to the previous working version from the menu on screen without losing your files.',

  'help.code.c.title': 'This computer could not start',
  'help.code.c.lead':
    'No sign-in or setup screen could be shown, or the computer found part of an account it does not know.',
  'help.code.c.whatHappenedTitle': 'What happened',
  'help.code.c.whatHappenedBody':
    'The system started, but could not show the sign-in or setup screen, or encountered an unfamiliar account record. Choose Try the earlier version from the menu on screen to return to a working system without losing your files.',

  'help.code.d.title': 'This computer could not start',
  'help.code.d.lead':
    'The first stage of start-up failed and the system could not be opened.',
  'help.code.d.whatHappenedTitle': 'What happened',
  'help.code.d.whatHappenedBody':
    'Early start-up could not open the operating system. Choose Try the earlier version from the menu on screen without losing your files, or note the code if the problem returns.',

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

  'notFound.eyebrow': '404',
  'notFound.title': 'Page not found',
  'notFound.description': 'The page you requested does not exist on {brand}.',
  'notFound.backHome': 'Back to Overview',
} as const

export type MessageKey = keyof typeof EN_MESSAGES
export type Messages = Record<MessageKey, string>
