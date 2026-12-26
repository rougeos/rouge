import type { GuideChapter } from './types'

export const EN_GUIDE_CHAPTERS: readonly GuideChapter[] = [
  {
    number: '01',
    slug: 'overview',
    shortTitle: 'Getting Started',
    title: 'Getting Started & The Five Guarantees',
    summary: 'The core mental model behind {brand}: calm predictability, five system-wide guarantees, and a map of the guide.',
    lead: '{brand} is built around one idea: a personal computer should feel calm, fast, and predictable every time you open the lid. Instead of asking you to babysit packages, hidden background apps, or sprawling dotfiles, the operating system holds a small set of clear rules across every layer.',
    status: 'in-development',
    statusNote: 'Core architecture decided; base system builds run in CI while the desktop shell and apps are in active development.',
    rfds: ['D63', 'D84', 'D85', 'D86', 'D87', 'D88', 'D173'],
    sections: [
      {
        id: 'what-feels-different',
        title: 'What makes {brand} feel different',
        paragraphs: [
          'Most desktop operating systems accumulated decades of overlapping rules. Files scatter across hidden folders, background helpers start silently at sign-in, and a single broken update or frozen full-screen app can derail your afternoon.',
          '{brand} starts from a clean slate with classic desktop clarity (`D63`) — straightforward layouts, crisp typography, and immediate responsiveness before visual gimmicks. Underneath, the system itself is read-only and verified, your personal data lives in three clear folders, apps stay inside strict sandboxes, and development tools live in containers.',
        ],
        callout: {
          tone: 'status',
          title: 'Honest pre-release status',
          body: '{brand} is in active development and not yet ready for daily driver installation. Throughout this guide, each chapter notes which foundations are already built and tested in the base system versus which desktop features are still being built or designed for launch.',
        },
        rfds: ['D63'],
      },
      {
        id: 'the-five-guarantees',
        title: 'The five guarantees',
        paragraphs: [
          'Before designing individual windows or menus, {brand} sets five promises that hold across the entire operating system — enforced jointly by the compositor, the desktop shell, the app framework, and the base system.',
        ],
        diagram: 'guarantees-grid',
        rfds: ['D84', 'D85', 'D86', 'D87', 'D88', 'D173'],
      },
      {
        id: 'how-guarantees-are-enforced',
        title: 'How the system keeps those promises',
        paragraphs: [
          'A guarantee only matters if an app cannot quietly opt out of it. {brand} settles eight concrete rules (`D173`) so that enforcement lives in the OS rather than in polite app conventions:',
        ],
        keyPoints: [
          {
            title: 'Compositor takes input first',
            body: 'The reserved return-to-desktop action is handled before any app sees keyboard or pointer events, releasing full-screen locks, hidden cursors, and frozen windows.',
          },
          {
            title: 'Explicit consent for sign-in & background runs',
            body: 'An app can start at sign-in only through a system dialog defaulting to "no", and running with no visible window always carries a system-drawn status indicator (system core apps such as Files are exempt).',
          },
          {
            title: 'Indicators cover camera, mic, screen, and location',
            body: 'Hardware access and screen recording indicators are drawn by the desktop itself, even over full-screen apps, so no application can hide or suppress them.',
          },
          {
            title: 'System-named holders for "in use" errors',
            body: 'When a file, port, device, or lock is busy, the operating system identifies the responsible app in plain language instead of leaving you with an anonymous error dialog.',
          },
        ],
        callout: {
          tone: 'info',
          title: 'What is built today',
          body: 'The base-system architecture and choices (`D173`) are decided, with compositor and base enforcement being built and verified step by step as the desktop shell matures.',
        },
        rfds: ['D173'],
      },
      {
        id: 'guide-map',
        title: 'A quick map of this guide',
        paragraphs: [
          'Each chapter below explains one part of the {brand} mental model in plain English and links straight to the underlying Request for Discussion (RFD) decision records whenever you want the engineering rationale.',
        ],
        diagram: 'chapter-map',
      },
    ],
  },
  {
    number: '02',
    slug: 'three-folders',
    shortTitle: 'Your Three Folders',
    title: 'Your Three Folders',
    summary: 'How user/, apps/, and config/ keep your home spotless, why Trash stays private, and how app removal stays clean.',
    lead: 'Open your home folder on a traditional Linux desktop and you are greeted by dozens of hidden dotfiles and scattered caches. On {brand}, every person’s encrypted home contains exactly three folders — `user/`, `apps/`, and `config/` — and nothing writes loose files beside them.',
    status: 'active',
    statusNote: 'Three-folder home layout and sibling private Trash architecture are decided and built into the account service.',
    rfds: ['D25', 'D32', 'D415', 'D516', 'D520'],
    sections: [
      {
        id: 'the-three-folder-model',
        title: 'Everything in its place',
        paragraphs: [
          'Keeping personal documents, application data, and system settings in three separate folders makes your computer understandable at a glance. You always know what belongs to you, what belongs to an app, and what resets the system back to like-new.',
        ],
        diagram: 'folder-tree',
        keyPoints: [
          {
            title: '`user/` — Your files, and only your files',
            body: 'Documents, photos, projects, downloads, and folders you create. Neither the OS nor installed apps drop hidden configuration clutter here.',
          },
          {
            title: '`apps/` — One tidy folder per app (`D32`)',
            body: 'Each app gets its own isolated subfolder (`apps/<app>/data/`) plus a small `app.toml` record of its installation and permissions. Rebuildable `cache/` and `tmp/` folders stay separated and are skipped by history and backups.',
          },
          {
            title: '`config/` — Your personal system settings',
            body: 'Desktop preferences, keyrings, fonts, account card, and per-user Flatpak runtimes. Clearing `apps/` and `config/` returns your account to a clean state without touching a single file in `user/`.',
          },
        ],
        rfds: ['D25', 'D32'],
      },
      {
        id: 'why-dotfiles-stay-out',
        title: 'Why dotfiles never clutter your home',
        paragraphs: [
          'Because the top level of your home folder is owned by the system and read-only to apps, no program can quietly create `.somethingrc` files beside your documents. Every sandboxed app sees its own private home inside its `apps/<app>/` directory instead.',
          'The result is a Files view that hides nothing: you never need a "Show hidden files" toggle just to figure out what is taking up disk space.',
        ],
        rfds: ['D25', 'D32'],
      },
      {
        id: 'private-trash',
        title: 'A Trash that stays private from apps',
        paragraphs: [
          'On most desktops, Trash is a hidden directory inside your home folder — which means any app granted access to your files can silently browse everything you threw away, along with metadata showing where each file came from.',
          'On {brand}, Trash stands beside your files on the same encrypted volume rather than inside `user/` (`D516`, `D415`). Because both live on the same volume, moving a large folder to Trash is an instant rename rather than a slow copy, yet apps granted access to `user/` simply never see Trash at all.',
        ],
        callout: {
          tone: 'info',
          title: 'Safe across updates and rollbacks',
          body: 'The sibling Trash layout (`D415`) is rolled out in two compatible system versions so an older system image can always open your account cleanly if you ever roll back.',
        },
        rfds: ['D415', 'D516'],
      },
      {
        id: 'clean-app-removal',
        title: 'Removing an app cleanly',
        paragraphs: [
          'Because each app’s program files and saved data live apart, uninstalling never leaves mystery crumbs behind — and never silently destroys work you meant to keep.',
          'When you move a removable app to Trash in Files, the system asks a simple question before erasing anything (`D520`): remove just the app (keeping your saved data if you reinstall later), or remove the app together with all of its data. Cancelling leaves both untouched, and built-in system apps stay protected.',
        ],
        rfds: ['D520'],
      },
    ],
  },
  {
    number: '03',
    slug: 'accounts',
    shortTitle: 'Accounts & Encryption',
    title: 'Accounts, Encryption & Recovery',
    summary: 'Per-user encrypted folders unlocked at sign-in, strict isolation between people, first-setup handoff, and safe resets.',
    lead: '{brand} is designed for real multi-user machines from the start. The operating system itself is verified rather than encrypted, while each person’s folder is individually encrypted and unlocked only when they sign in.',
    status: 'in-development',
    statusNote: 'Multi-user encrypted folders and isolation are built into the account service; TPM binding and cloud recovery-key escrow are decided and in progress.',
    rfds: ['D22', 'D28', 'D120', 'D158', 'D528'],
    sections: [
      {
        id: 'verified-os-encrypted-users',
        title: 'Verified OS, encrypted personal folders',
        paragraphs: [
          'Instead of wrapping the whole disk in one shared password that every user has to know before boot, {brand} separates system integrity from personal privacy (`D28`). The OS image contains zero personal data and is cryptographically verified at boot; each person’s home folder is its own encrypted volume unlocked by their password at sign-in.',
        ],
        diagram: 'account-vaults',
        keyPoints: [
          {
            title: 'Zero cross-user access (`D158`)',
            body: 'One account on a shared computer can never list, read, or write another account’s files — not even if someone loosens file permissions inside their own folder. Even an administrator cannot open another person’s encrypted folder.',
          },
          {
            title: 'Tiny shared machine config',
            body: 'Only settings that truly belong to the physical machine — such as hostname, Wi-Fi networks, and Bluetooth pairings — are shared across accounts. Everything else lives inside your own encrypted folder.',
          },
          {
            title: 'Fast key eviction on sign-out',
            body: 'When you sign out, the account service closes your folder and clears its encryption key from memory within a bounded time so your files return to rest immediately.',
          },
        ],
        rfds: ['D22', 'D28', 'D158'],
      },
      {
        id: 'tpm-and-recovery',
        title: 'Hardware binding and your recovery key',
        paragraphs: [
          'With a password alone, someone who steals a drive could try guessing passwords offline or boot a tampered operating system to capture it. To prevent both, {brand} binds each person’s folder key to the machine’s TPM security chip alongside their password under our signed system (`D120`).',
          'Because hardware binding ties unlocking to that specific machine and genuine OS state, every account also receives a recovery key. If you move a drive, clear firmware settings, or replace hardware, your recovery key unlocks your folder and backups cleanly.',
        ],
        callout: {
          tone: 'status',
          title: 'Planned for launch: recovery key escrow',
          body: 'TPM-bound unlocking and optional cloud recovery-key holding are decided (`D120`) and not yet built. Until cloud services exist, keeping a written or printed copy of your recovery key is the way to preserve access across hardware changes.',
        },
        rfds: ['D120'],
      },
      {
        id: 'first-setup-handoff',
        title: 'First setup, and adding more people later',
        paragraphs: [
          'When you turn on a fresh machine, the first person walks through one continuous setup flow (`D528`): keyboard, optional network (you can set up completely offline), time zone, and creating the first administrator account. Once you sign in, setup hands off smoothly to personal preferences without asking machine questions twice.',
          'If setup is interrupted partway through, your saved answers let you pick up where you left off. Additional users added later skip the machine steps and go straight to their own personal onboarding.',
        ],
        rfds: ['D528'],
      },
      {
        id: 'reset-without-losing-files',
        title: 'Resetting the system without losing your files',
        paragraphs: [
          'Because the OS image holds no personal state and your three folders separate documents (`user/`) from app state (`apps/`) and preferences (`config/`), repairing or resetting a machine is predictable rather than nerve-racking.',
          'You can refresh system settings without touching `user/`, or restore your entire encrypted account onto a freshly installed machine from an off-machine backup using your password or recovery key.',
        ],
        rfds: ['D25', 'D28'],
      },
    ],
  },
  {
    number: '04',
    slug: 'apps',
    shortTitle: 'Apps & Permissions',
    title: 'Apps & Permissions',
    summary: 'Sandboxed Flatpak apps, a "block everything" default, one clear first-launch permission dialog, and seamless background updates.',
    lead: 'Every application you install on {brand} runs inside a sandbox (`D21`), starting from "block everything" (`D184`) rather than trusting whatever broad access an app’s package requests. You approve permissions once in plain language, and random unsandboxed downloads simply do not run.',
    status: 'in-development',
    statusNote: 'Flatpak per-user installation and file-boundary rules exist in base builds; full "block everything" enforcement, the first-launch permission dialog, and seamless window-swap updates are in active development.',
    rfds: ['D21', 'D124', 'D184', 'D190', 'D143', 'D204', 'D413', 'D170'],
    sections: [
      {
        id: 'one-sandboxed-app-model',
        title: 'One app model: sandboxed Flatpak & Flathub',
        paragraphs: [
          '{brand} uses Flatpak as its single app model (`D21`), installed per user inside your own account so one person’s apps never leak into another’s. The full Flathub catalogue is supported out of the box (`D124`), alongside our own built-in apps.',
          'Unlike traditional Linux desktops where a downloaded AppImage, shell script, or binary can execute freely with full access to your account, {brand} enforces a hard rule (`D413`): nothing runs outside a sandbox except the operating system’s own signed programs. If you want to run developer builds or command-line tools, they run cleanly inside containers.',
        ],
        callout: {
          tone: 'status',
          title: 'Enforcement status',
          body: 'The "no unsandboxed executables" policy (`D413`) is decided for product images and is still being implemented (development images currently permit running test binaries while enforcement is built).',
        },
        rfds: ['D21', 'D124', 'D413'],
      },
      {
        id: 'block-everything-default',
        title: 'Starting from "block everything"',
        paragraphs: [
          'Stock Flatpak grants whatever an app’s manifest asks for — including broad holes like running commands on the host or reading the entire home directory. {brand} refuses that default (`D184`): every permission starts blocked and had to earn its place in an explicit audit (`D190`).',
        ],
        keyPoints: [
          {
            title: 'Allowed by default when needed',
            body: 'Wayland display, graphics acceleration (GPU), sound playback, network access (without changing system network settings), and network status.',
          },
          {
            title: 'Requires your explicit yes',
            body: 'Microphone recording, camera, notifications, general access to your `user/` folder (or single files via the file picker), and specific USB/input devices approved through a system dialog.',
          },
          {
            title: 'Permanently removed from apps',
            body: 'Escaping the sandbox to run commands on the host, accessing the whole session or system bus, debugging other processes, reading shared SSH/GPG key agents, or snooping hardware identifiers.',
          },
        ],
        rfds: ['D184', 'D190'],
      },
      {
        id: 'one-permission-dialog',
        title: 'One clear permission dialog at first launch',
        paragraphs: [
          'Nobody enjoys being interrupted by five popups in a row — nor discovering months later that an app silently had microphone access. {brand} takes the middle path (`D143`): the first time you open a new app, one calm dialog shows where the app came from, flags any potential risk, and lets you toggle each requested permission.',
          'App authors can also include a short, plain-English reason next to each permission (`D204`) — such as "Camera: to scan a document" — so you know why it is asking before you decide. After that, the app does not nag you again unless an update asks for a brand-new permission (or you let an app ask once more for a feature you previously declined).',
        ],
        diagram: 'permission-dialog',
        rfds: ['D143', 'D204'],
      },
      {
        id: 'seamless-app-updates',
        title: 'Seamless background app updates (long-term vision)',
        paragraphs: [
          'Our long-term goal (`D170`) is that updating an app feels invisible. Apps that declare exact state restoration — keeping open documents, scroll positions, and unfinished drafts intact — can be updated quietly when untouched for a while.',
          'The desktop holds a snapshot of the window in place while the new version installs and restarts in the exact same position. An app doing active work (recording, exporting, or on a call) signals the OS not to interrupt it.',
        ],
        callout: {
          tone: 'info',
          title: 'Planned feature',
          body: 'Background window-swap updates (`D170`) are part of the long-term vision and not yet built. Our first-party apps are already being designed to save working state continuously so they reopen cleanly.',
        },
        rfds: ['D170'],
      },
    ],
  },
  {
    number: '05',
    slug: 'updates',
    shortTitle: 'Updates & Rollback',
    title: 'System Updates & Rollback',
    summary: 'An immutable, from-source verified base, ~62.5 MiB delta downloads via layerkeep, power-cut safety, and smart rollback.',
    lead: 'Updating an operating system should never leave you with half-installed packages or an unbootable computer. {brand} is built from source into a single verified, read-only system image — delivered in small layers and swapped atomically when you restart.',
    status: 'active',
    statusNote: 'Immutable BuildStream builds, layerkeep (~62.5 MiB sealed updates), and smart rollback protection are built and verified in CI.',
    rfds: ['D18', 'D102', 'D141', 'D185'],
    sections: [
      {
        id: 'immutable-from-source-base',
        title: 'Built from source, verified on disk',
        paragraphs: [
          '{brand} has no traditional package manager mutating `/usr` in place (`D18`). Every system component is built from pinned source inputs with BuildStream and delivered as a bootc OCI image. Bit-for-bit reproducible builds are measured continuously.',
          'Everything the machine executes outside your encrypted user folders and tiny shared machine config is verified to be byte-for-byte identical to the signed image we shipped (`D102`). That is a hard system guarantee, not a best effort.',
        ],
        rfds: ['D18', 'D102'],
      },
      {
        id: 'small-delta-updates',
        title: 'Small, fast updates with layerkeep',
        paragraphs: [
          'Shipping a full immutable image as one monolithic blob would mean downloading over 2 GiB for every tiny bug fix. Instead, our own layer-cutting tool, `layerkeep`, splits the sealed image into 93 deterministic layers (`D141`).',
          'Because the updater skips every layer your machine already holds, a typical update to one of our components downloads roughly 62.5 MiB (mostly the newly signed kernel image that carries the fingerprint of the whole system) instead of re-downloading ~2.4 GiB — while keeping the cryptographic integrity fingerprint completely unchanged.',
        ],
        diagram: 'update-layers',
        rfds: ['D141'],
      },
      {
        id: 'power-cut-safe-and-smart-rollback',
        title: 'Power-cut safe, with rollback that remembers',
        paragraphs: [
          'Updates download and stage in the background while you keep working. Nothing changes in your running session until you restart, and losing power mid-download or mid-stage simply leaves your current system untouched.',
          'Your computer always keeps two full OS images on disk: the one you are running and the previous working version. If a new update ever misbehaves, rolling back takes one restart — and {brand} remembers your choice (`D185`):',
        ],
        keyPoints: [
          {
            title: 'Never auto-updates back to the broken version',
            body: 'Once you roll back from a version, automatic updates skip it permanently so your machine never puts you back on an image that already gave you trouble.',
          },
          {
            title: 'Clear warning if you want to retry manually',
            body: 'The rolled-back version remains visible in Settings with a plain warning and no nagging prompts, and re-installing it while still on disk is instant.',
          },
          {
            title: 'Automatic updates resume on the next release',
            body: 'When a newer version arrives, automatic updates resume cleanly while keeping your last known-good version as the rollback safety net. No update ever moves you backwards to an older version number automatically.',
          },
        ],
        callout: {
          tone: 'status',
          title: 'What is built vs. coming next',
          body: 'The smart rollback logic and version ordering are already built into the OS update command and checked on every build (`D185`). The Settings warning UI, optional crash telemetry, and automatic error-signature matching are planned as the desktop and cloud services mature.',
        },
        rfds: ['D185'],
      },
    ],
  },
  {
    number: '06',
    slug: 'backup',
    shortTitle: 'Snapshots & Backups',
    title: 'Snapshots & Backups',
    summary: '15-minute local btrfs history and Time Machine-simple encrypted restic backups to USB drives or S3.',
    lead: 'Accidents happen — a file deleted by mistake, a bad app edit, or a lost laptop. {brand} combines automatic local filesystem snapshots with off-machine encrypted backups so getting back one file, one app’s data, or your entire account feels effortless.',
    status: 'planned',
    statusNote: 'Local 15-minute btrfs snapshot policy (`D115`, `D126`) and encrypted restic off-machine backups (`D100`, `D116`) are decided launch features currently in development.',
    rfds: ['D115', 'D126', 'D100', 'D116'],
    sections: [
      {
        id: 'one-rule-for-history-and-backup',
        title: 'One simple rule: what has history is backed up',
        paragraphs: [
          'Inside your encrypted home folder, `user/`, `apps/`, and `config/` are each btrfs subvolumes that can be snapshotted instantaneously using copy-on-write (sharing unchanged data blocks at zero extra disk cost until files change).',
          'Off-machine backup reads straight from those frozen local snapshots, so you never have to maintain two separate exclusion lists. Your documents, durable app data (`apps/<app>/data/`), and personal settings are included automatically, while rebuildable app caches (`cache/`, `tmp/`), downloadable Flatpak runtimes, and the OS image itself are skipped.',
        ],
        rfds: ['D100', 'D115'],
      },
      {
        id: 'local-and-off-machine-tiers',
        title: 'Local snapshots + off-machine backups',
        paragraphs: [
          'Local snapshots protect you instantaneously from everyday mistakes right on your machine (`D115`, `D126`). Off-machine backups protect you if the computer itself is lost, stolen, or damaged (`D100`, `D116`), using the mature, open-source `restic` repository format with client-side encryption and deduplication.',
        ],
        diagram: 'retention-timeline',
        keyPoints: [
          {
            title: 'Encrypted before leaving your computer',
            body: 'Every user owns a separate encrypted backup repository. Several people can back up to the same external USB drive without anyone — not even the machine’s administrator — being able to read someone else’s backup.',
          },
          {
            title: 'Resumable and destination-agnostic',
            body: 'At launch, backups support both external USB drives and S3-compatible cloud storage using the exact same encrypted format. If you unplug a drive or close your laptop mid-backup, the next run picks up right where it left off.',
          },
          {
            title: 'History never blocks you from saving',
            body: 'Old local snapshots thin automatically during idle moments and give way if disk space runs low, so snapshot history never prevents you from saving your own work.',
          },
        ],
        rfds: ['D115', 'D126', 'D100', 'D116'],
      },
      {
        id: 'restoring-anything',
        title: 'Restoring one file, one app, or a whole account',
        paragraphs: [
          'You do not have to think about whether an older version lives on your SSD or on your backup drive. The planned "Versions" view in Files presents one continuous timeline flowing seamlessly from local snapshots back into your off-machine backups.',
          'Need to undo a broken app database? Restore that single app’s `apps/<app>/data/` folder to Tuesday without touching anything else. Setting up a new computer? Choose "Restore from a backup" during first-time setup, enter your password or recovery key, and your files, settings, and app list return while your apps re-download cleanly in the background.',
        ],
        callout: {
          tone: 'status',
          title: 'Launch feature in active development',
          body: 'Both continuous btrfs snapshots and encrypted `restic` backups are decided launch features (`D100`, `D115`, `D116`, `D126`) with snapshot proofs already measured, while the background services and Files "Versions" interface are still being built.',
        },
        rfds: ['D100', 'D116'],
      },
    ],
  },
  {
    number: '07',
    slug: 'containers',
    shortTitle: 'Dev Environments',
    title: 'Dev Environments & Containers',
    summary: 'No host system terminal on product images, Administrator Dev Mode, built-in rootless Podman, and linked sandboxed editors.',
    lead: 'Most Linux setups force developers to install language toolchains, libraries, and random curl-piped scripts directly onto their host OS — slowly turning a clean workstation into fragile state. On {brand}, your host system stays spotless and every development environment runs in a container.',
    status: 'in-development',
    statusNote: 'Rootless Podman per person and container isolation tests run in base builds; Administrator Dev Mode, linked editor UI, and multi-env Terminal are decided and being built.',
    rfds: ['D502', 'D420', 'D400', 'D409'],
    sections: [
      {
        id: 'no-host-terminal',
        title: 'Why product images keep no host system terminal',
        paragraphs: [
          'On a product install of {brand}, there is no terminal that drops you into the host operating system (`D502`). Everyday users never need one, and keeping the host free of ad-hoc shells preserves the integrity guarantee (`D102`) and sandbox boundary (`D413`).',
          'That does not slow developers down — it gives them a cleaner workspace. Only dedicated development images used to build the OS itself expose a host shell; on product installs, our built-in Terminal opens straight into your development containers.',
        ],
        rfds: ['D502'],
      },
      {
        id: 'dev-mode-and-podman',
        title: 'Administrator Dev Mode & built-in rootless Podman',
        paragraphs: [
          'Because non-technical users should never stumble into container settings by accident, Dev Environments live quietly in Settings and appear only after an administrator turns on Dev Mode (`D420`). Once enabled, your account gets a ready-to-use first environment automatically.',
          'Underneath, {brand} ships built-in rootless Podman per person (`D400`):',
        ],
        diagram: 'container-bridge',
        keyPoints: [
          {
            title: 'Docker tools work out of the box',
            body: 'Podman exposes a per-user Docker-compatible API socket, so `docker`, Compose files, and dev-container workflows run unchanged — pulling from any registry you name.',
          },
          {
            title: 'Scoped to your account, optional GPU passthrough',
            body: 'Container images live inside your own encrypted folder (so deleting an account removes its images cleanly), and a graphics card can be passed into a container when explicitly requested via standard CDI — never granted by default.',
          },
          {
            title: 'One terminal across many environments',
            body: 'Each environment is designed to expose a Rex-protocol server (`D420`, `D502`) so a single built-in Terminal can connect to and multiplex across all of your dev environments without opening a separate terminal per project.',
          },
        ],
        rfds: ['D400', 'D420', 'D502'],
      },
      {
        id: 'linking-editors',
        title: 'How sandboxed code editors talk to your dev environment',
        paragraphs: [
          'A code editor installed from Flathub stays inside its normal sandbox — it never gets permission to run arbitrary commands on the host (`D190`). Instead, you link the editor to a specific dev environment (`D409`, `D420`).',
          'When an editor is linked to an environment named `work`, the OS gives that editor the scoped container engine for `work` alone and redirects any "host command" the editor tries to run right inside `work`’s container. Your editor gets full access to your project’s compilers, debuggers, linters, and Docker tools — while the rest of your computer and your other projects remain completely untouched.',
        ],
        callout: {
          tone: 'status',
          title: 'What is built vs. in design',
          body: 'Rootless Podman, per-user subordinate IDs, and per-environment container isolation checks are already working in base builds (`D400`, `D409`). The Settings Dev Mode panel, editor-linking UI, and multi-environment Terminal (`D420`, `D502`) are decided and not yet built.',
        },
        rfds: ['D409', 'D420'],
      },
    ],
  },
  {
    number: '08',
    slug: 'agents',
    shortTitle: 'AI Agents & Safety',
    title: 'AI Agents & Safety',
    summary: 'Opt-in agents running in isolated environments, the proposed 7-tool OS interface with visible marks and panic stop, and snapshot undo.',
    lead: 'AI agents on {brand} are strictly opt-in: nothing runs in the background or reads your screen unless you ask it to. When you do put an agent to work, the operating system provides isolation, clear consent, visible indicators, and instant snapshot undo by design.',
    status: 'proposal',
    statusNote: 'Core safety principles (`D4`–`D6`, `D37`, `D38`) are decided; the unified 7-tool app interface (spec 38) is an active proposal validated in an early trial, while the Agent Manager app is planned.',
    rfds: ['D4', 'D5', 'D6', 'D37', 'D38'],
    sections: [
      {
        id: 'isolated-agent-environments',
        title: 'Opt-in agents in isolated environments',
        paragraphs: [
          'Instead of giving an AI assistant unrestricted shell access to your live desktop, {brand} runs each agent inside its own isolated environment with a virtual, software-rendered invisible desktop (`D4`, `D5`). Harnesses such as Claude Code, Codex, and Antigravity are planned to plug into this first-class Agent Manager (`D6`).',
          'By default, an agent can reach the files in your `user/` folder that you ask it to work on, while your system `config/` and other apps’ private data remain out of reach unless you explicitly grant access.',
        ],
        rfds: ['D4', 'D5', 'D6'],
      },
      {
        id: 'unified-app-interface',
        title: 'One system interface for every app (proposed)',
        paragraphs: [
          'On traditional desktops, either every app has to build its own custom MCP server or an agent resorts to brittle screen-scraping. Our proposed design (`specs/38-agents-use-apps.md`) replaces both with one standard OS-managed interface.',
          'Each first-party app declares a short table of actions and readings — right beside its keyboard shortcuts — marking what a mistake would cost. Every agent sees the same seven system tools, and for third-party apps that declare nothing, the OS offers a safe numbered accessibility fallback.',
        ],
        diagram: 'agent-safety',
        keyPoints: [
          {
            title: 'Consent, visible marks, and one panic stop',
            body: 'The system asks you the first time an agent wants to use an app. While an agent is acting, the desktop shows a clear in-use mark, keeps a full audit log of every action, and gives you one place to stop it immediately.',
          },
          {
            title: 'Separate selection & full app Undo',
            body: 'An agent works on the items it names without hijacking your cursor or changing what you currently have selected, and its edits enter the app’s standard Undo history.',
          },
          {
            title: 'Honest limits against prompt injection',
            body: 'No UI permission layer alone can make an agent immune to malicious text in an email or web page. Data written by others is tagged clearly, external actions always ask again, and cutting network access remains the hard barrier against exfiltration.',
          },
        ],
        callout: {
          tone: 'status',
          title: 'Proposal validated in an early trial',
          body: 'The one-interface rule is decided; the 7-tool design in `specs/38-agents-use-apps.md` is a proposal validated in an initial trial (an isolated client running actions cleanly against a declared app and four unmodified apps) and is not yet shipped.',
        },
        rfds: ['D4', 'D5'],
      },
      {
        id: 'continuous-snapshot-undo',
        title: 'Undoing agent work with continuous snapshots',
        paragraphs: [
          'Because agents work directly on your live files (`D38`), your editor and preview tools see changes immediately with zero awkward syncing. Underneath, continuous btrfs snapshots (`D37`) paired with kernel-level attribution let the system record which agent task changed which files.',
          'Clicking "Undo this task" restores only the files that specific agent task modified from the snapshot taken before it began. If you edited one of those files yourself afterward, your version is preserved safely alongside the agent’s before-version.',
        ],
        callout: {
          tone: 'caution',
          title: 'What snapshots cannot undo',
          body: 'Filesystem snapshots can reverse any local file edit or accidental deletion in an instant, but they cannot unsend an email, reverse a pushed git commit, or undo a cloud API call. That is why external actions (`reachesOthers`), network rules, and credential isolation live in separate OS guardrails.',
        },
        rfds: ['D37', 'D38'],
      },
    ],
  },
]
