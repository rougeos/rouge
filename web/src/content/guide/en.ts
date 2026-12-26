import type { GuideChapter } from './types'

export const EN_GUIDE_CHAPTERS: readonly GuideChapter[] = [
  {
    number: '01',
    slug: 'overview',
    shortTitle: 'Getting Started',
    title: 'Getting Started & The Five Guarantees',
    summary: 'How {brand} is structured, the five guarantees the OS holds for you, and where each topic lives in this guide.',
    lead: 'This guide explains how {brand} works as a daily computer: where your files live, how apps get permissions, how updates roll back, and how containers and agents fit in. Every rule below holds across the whole operating system.',
    status: 'in-development',
    statusNote: 'Base system builds run in CI today. The desktop shell and first-party apps are still being built.',
    rfds: ['D63', 'D84', 'D85', 'D86', 'D87', 'D88', 'D173'],
    sections: [
      {
        id: 'what-feels-different',
        title: 'How {brand} is put together',
        paragraphs: [
          'The operating system itself is a read-only, verified image. Your personal files live in three folders inside an encrypted home volume. Installed apps run inside Flatpak sandboxes, and developer toolchains run in containers.',
          'The desktop follows classic macOS usability principles (`D63`): clear layouts, readable type, and quick response ahead of visual effects. Nothing modifies `/usr`, no app drops dotfiles next to your documents, and no background program starts without telling you.',
        ],
        callout: {
          tone: 'status',
          title: 'Pre-release status',
          body: '{brand} is in active development and not ready for daily use. Each chapter notes what is already built in the base image and what is still in progress or planned for launch.',
        },
        rfds: ['D63'],
      },
      {
        id: 'the-five-guarantees',
        title: 'The five guarantees',
        paragraphs: [
          '{brand} sets five rules that hold no matter which app you are running. The compositor, shell, app framework, and base system enforce them together.',
        ],
        diagram: 'guarantees-grid',
        rfds: ['D84', 'D85', 'D86', 'D87', 'D88', 'D173'],
      },
      {
        id: 'how-guarantees-are-enforced',
        title: 'How those guarantees hold up',
        paragraphs: [
          'Apps cannot opt out of these rules. Eight decisions (`D173`) place enforcement in the OS itself:',
        ],
        keyPoints: [
          {
            title: 'The compositor handles the way home first',
            body: 'The reserved return-to-desktop action runs before any app sees keyboard or pointer input. It drops full-screen locks, restores hidden cursors, and works even when the front app has frozen.',
          },
          {
            title: 'Sign-in and background runs stay visible',
            body: 'An app can start at sign-in only after you approve a system dialog that defaults to "no". Any app running without a window gets a status indicator drawn by the desktop (system core apps such as Files are exempt).',
          },
          {
            title: 'Hardware indicators stay on top',
            body: 'The desktop draws camera, microphone, screen recording, and location indicators over every window, including full-screen apps. No app can hide them.',
          },
          {
            title: 'Busy errors name the holder',
            body: 'When a file, port, device, or lock is in use, the system looks up the process and names the app holding it.',
          },
        ],
        callout: {
          tone: 'info',
          title: 'Build status',
          body: 'These eight rules (`D173`) are decided. Base-system and compositor enforcement is being built and tested piece by piece alongside the desktop shell.',
        },
        rfds: ['D173'],
      },
      {
        id: 'guide-map',
        title: 'What this guide covers',
        paragraphs: [
          'Each chapter covers one part of the system and links to the architecture decision records (RFDs) behind it if you want the trade-offs and technical detail.',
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
    summary: 'How user/, apps/, and config/ organize your home volume, why Trash stays private, and how app removal works.',
    lead: 'Your encrypted home volume contains exactly three folders: `user/`, `apps/`, and `config/`. Nothing writes stray files beside them.',
    status: 'active',
    statusNote: 'The three-folder layout and sibling private Trash design are decided and implemented in the account service.',
    rfds: ['D25', 'D32', 'D415', 'D516', 'D520'],
    sections: [
      {
        id: 'the-three-folder-model',
        title: 'One place for each kind of file',
        paragraphs: [
          'Separating documents, app data, and system settings keeps your home directory legible. You can see right away what you created, what an app stored, and what belongs to system preferences.',
        ],
        diagram: 'folder-tree',
        keyPoints: [
          {
            title: '`user/` holds your files',
            body: 'Documents, photos, projects, and downloads. Neither the OS nor apps create hidden config files here.',
          },
          {
            title: '`apps/` gives each app its own folder (`D32`)',
            body: 'Every app stores durable data in `apps/<app>/data/` alongside a small `app.toml` manifest of its source and permissions. Caches (`cache/`, `tmp/`) stay separate and are skipped by snapshots and backups.',
          },
          {
            title: '`config/` holds your system settings',
            body: 'Preferences, keyrings, fonts, your account card, and per-user Flatpak runtimes. Clearing `apps/` and `config/` resets your account to a fresh state without touching `user/`.',
          },
        ],
        rfds: ['D25', 'D32'],
      },
      {
        id: 'why-dotfiles-stay-out',
        title: 'No dotfiles in your home folder',
        paragraphs: [
          'The top level of your home directory is owned by the system and read-only to apps. Programs cannot drop `.config` or `.somethingrc` files next to your folders. Each sandboxed app sees its own private home inside `apps/<app>/`.',
          'Files shows everything that is actually there. You never have to toggle hidden files to find out what is filling your drive.',
        ],
        rfds: ['D25', 'D32'],
      },
      {
        id: 'private-trash',
        title: 'Trash stays private from apps',
        paragraphs: [
          'On most Linux desktops, Trash is a hidden folder inside your home directory. Any app with access to your home can read discarded files and see where they came from.',
          'On {brand}, Trash sits beside `user/` on the same encrypted volume (`D516`, `D415`). Because both share one volume, moving a large folder to Trash is a fast rename, not a copy. Because Trash sits outside `user/`, apps granted access to your files never see it.',
        ],
        callout: {
          tone: 'info',
          title: 'Rollback compatibility',
          body: 'The sibling Trash layout (`D415`) rolls out across two compatible system releases so rolling back to an older OS image still opens your account properly.',
        },
        rfds: ['D415', 'D516'],
      },
      {
        id: 'clean-app-removal',
        title: 'Removing an app',
        paragraphs: [
          'Program files and saved app data live separately. Moving a removable app to Trash in Files prompts you before anything is deleted (`D520`): remove just the app and keep its saved data, or remove both.',
          'Cancelling leaves everything untouched. Built-in system apps cannot be deleted by accident.',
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
    summary: 'Per-user encrypted folders opened at sign-in, strict account isolation, first-time setup, and resetting without data loss.',
    lead: '{brand} separates OS integrity from personal privacy. The operating system is verified on disk, not encrypted. Each person gets an encrypted home volume that opens only when they sign in.',
    status: 'in-development',
    statusNote: 'Per-user encrypted folders and isolation are built into the account service. TPM binding and cloud recovery-key storage are decided and not yet built.',
    rfds: ['D22', 'D28', 'D120', 'D158', 'D528'],
    sections: [
      {
        id: 'verified-os-encrypted-users',
        title: 'Verified system, encrypted personal folders',
        paragraphs: [
          'A single full-disk password forces everyone sharing a computer to know the same boot passphrase. On {brand}, the OS image holds no personal data and is cryptographically verified at boot (`D28`). Each account has its own encrypted volume opened by that user’s password at sign-in (`D22`).',
        ],
        diagram: 'account-vaults',
        keyPoints: [
          {
            title: 'No cross-user file access (`D158`)',
            body: 'One account cannot list, read, or write another account’s files, even if the owner loosens file permissions. Administrators can remove an account or reset the machine, but they cannot open another person’s encrypted folder.',
          },
          {
            title: 'Small shared machine config',
            body: 'Only machine-wide settings are shared: hostname, Wi-Fi networks, and Bluetooth pairings. Everything else stays inside your encrypted folder.',
          },
          {
            title: 'Keys clear at sign-out',
            body: 'When you sign out, the account service closes your volume and evicts the encryption key from memory within a bounded time.',
          },
        ],
        rfds: ['D22', 'D28', 'D158'],
      },
      {
        id: 'tpm-and-recovery',
        title: 'TPM binding and your recovery key',
        paragraphs: [
          'With a password alone, someone who pulls your SSD can brute-force passwords offline or boot a modified OS to capture what you type. To block both, {brand} binds each folder key to the machine’s TPM chip alongside your password, tied to our signed system (`D120`).',
          'Hardware binding means moving a drive to another PC, clearing firmware, or turning off Secure Boot requires your recovery key. Every account gets one, and the same recovery key opens your off-machine backups.',
        ],
        callout: {
          tone: 'status',
          title: 'Planned for launch: recovery key escrow',
          body: 'TPM-bound sign-in and optional cloud recovery-key storage are decided (`D120`) and still to be built. Until cloud services ship, keep a written or printed copy of your recovery key somewhere safe.',
        },
        rfds: ['D120'],
      },
      {
        id: 'first-setup-handoff',
        title: 'First setup and extra accounts',
        paragraphs: [
          'On a new computer, the first person walks through one setup flow (`D528`): keyboard layout, optional network (offline setup works), time zone, and creating the administrator account. At first sign-in, setup hands straight over to personal choices without repeating machine questions.',
          'If setup is interrupted, saved answers let you continue where you stopped. People added to the computer later skip machine setup and go straight to their own onboarding.',
        ],
        rfds: ['D528'],
      },
      {
        id: 'reset-without-losing-files',
        title: 'Resetting without losing files',
        paragraphs: [
          'Because the OS image carries no personal state, refreshing system settings (`config/`) leaves `user/` alone. If you move to a new computer or reinstall from scratch, you restore your encrypted account from a backup using your password or recovery key.',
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
    summary: 'Per-user Flatpak apps, a "block everything" default, one permission dialog at first launch, and background app updates.',
    lead: 'Apps on {brand} are Flatpaks installed per user (`D21`). Every permission starts blocked (`D184`), you review what an app asks for once at first launch, and unsandboxed downloads do not run.',
    status: 'in-development',
    statusNote: 'Per-user Flatpak and file boundaries are in base builds. Full "block everything" enforcement, the first-launch permission dialog, and background window-swap updates are still being built.',
    rfds: ['D21', 'D124', 'D184', 'D190', 'D143', 'D204', 'D413', 'D170'],
    sections: [
      {
        id: 'one-sandboxed-app-model',
        title: 'Sandboxed Flatpak apps only',
        paragraphs: [
          'All installed apps use Flatpak (`D21`), stored inside each user’s own account. Flathub works out of the box (`D124`) alongside our built-in apps.',
          'Downloaded AppImages, shell scripts, and plain executables cannot run on the host (`D413`). Only the operating system’s own signed programs run outside a sandbox. Developer builds and command-line tools run inside containers.',
        ],
        callout: {
          tone: 'status',
          title: 'Enforcement status',
          body: 'Blocking unsandboxed executables (`D413`) is decided for product images and not yet enforced. Current development images still run test binaries while enforcement is built.',
        },
        rfds: ['D21', 'D124', 'D413'],
      },
      {
        id: 'block-everything-default',
        title: 'Everything starts blocked',
        paragraphs: [
          'Stock Flatpak grants whatever an app’s manifest asks for, including host command access or the whole home directory. {brand} drops that default (`D184`). Every permission starts off and went through an explicit audit (`D190`):',
        ],
        keyPoints: [
          {
            title: 'Granted when needed',
            body: 'Wayland display, GPU access, audio playback, network access (without changing system network settings), and network status.',
          },
          {
            title: 'Asked before granting',
            body: 'Microphone recording, camera, notifications, general access to `user/` (single files still go through the file picker), and specific USB or input devices approved through a system dialog.',
          },
          {
            title: 'Removed altogether',
            body: 'Running commands on the host, accessing the full session or system bus, debugging other processes, reading shared SSH or GPG key agents, and reading machine hardware IDs.',
          },
        ],
        rfds: ['D184', 'D190'],
      },
      {
        id: 'one-permission-dialog',
        title: 'One permission dialog on first launch',
        paragraphs: [
          'The first time you open a new app, one dialog shows where the app came from, flags any potential risk, and lists every permission it wants (`D143`). You toggle individual items off or on, and the app does not interrupt you again.',
          'Developers can attach a short reason to each request (`D204`), such as "Camera: to scan a document", which appears right beside the switch. The dialog returns only if a later app update asks for a new permission, or if an app makes its single allowed follow-up request for a permission you blocked earlier.',
        ],
        diagram: 'permission-dialog',
        rfds: ['D143', 'D204'],
      },
      {
        id: 'background-app-updates',
        title: 'Background app updates (planned)',
        paragraphs: [
          'Apps that save and restore their exact working state (open documents, scroll position, unsaved drafts) will eventually update in the background when you have not touched them for a while (`D170`).',
          'The desktop holds a picture of the window in place, swaps in the updated app, and reopens it in the same spot. An app that is recording, exporting, or on a call tells the OS not to restart it.',
        ],
        callout: {
          tone: 'info',
          title: 'Long-term goal',
          body: 'Window-swap app updates (`D170`) are decided as a long-term goal and not yet built. First-party apps already save working state continuously so they can restore open work after restarts.',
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
    summary: 'From-source verified OS images, ~62.5 MiB layered updates via layerkeep, power-cut safety, and smart rollback.',
    lead: '{brand} has no package manager editing system files in place. Every release is built from pinned sources into a verified read-only image, downloaded in small layers, and switched in on restart.',
    status: 'active',
    statusNote: 'BuildStream builds, layerkeep (~62.5 MiB sealed updates), and smart rollback protection are built and tested in CI.',
    rfds: ['D18', 'D102', 'D141', 'D185'],
    sections: [
      {
        id: 'immutable-from-source-base',
        title: 'Built from source and verified on disk',
        paragraphs: [
          'Every component in the base system is compiled from pinned inputs with BuildStream and shipped as a bootc OCI image (`D18`). Builds are checked continuously for bit-for-bit reproducibility.',
          'Everything the computer executes outside your encrypted user folders and small shared machine config is verified to match the exact signed image we built (`D102`).',
        ],
        rfds: ['D18', 'D102'],
      },
      {
        id: 'small-delta-updates',
        title: 'Small downloads with layerkeep',
        paragraphs: [
          'A single-layer OS image forces you to download over 2 GiB even for a one-line fix. Our layer-cutting tool, `layerkeep`, splits the sealed image into 93 deterministic layers (`D141`).',
          'The updater skips every layer already on your disk. A typical update to one of our components downloads about 62.5 MiB (mostly the newly signed kernel carrying the system fingerprint) rather than ~2.4 GiB, while keeping the exact same cryptographic tree hash.',
        ],
        diagram: 'update-layers',
        rfds: ['D141'],
      },
      {
        id: 'power-cut-safe-and-smart-rollback',
        title: 'Power-cut safe updates and smart rollback',
        paragraphs: [
          'Updates download and stage in the background while you work. Nothing changes until you reboot. If the battery dies or power cuts out halfway through, your running system boots untouched.',
          'Your disk always holds two full OS images: the one running now and the previous working release. If a new release misbehaves, you roll back with one restart, and the updater remembers (`D185`):',
        ],
        keyPoints: [
          {
            title: 'Auto-updates skip the rolled-back version',
            body: 'Once you roll back from a release, automatic updates will not install that version again.',
          },
          {
            title: 'Manual retry stays available with a warning',
            body: 'Settings still lists the version you left, with a plain warning and no prompts. Reinstalling it while it is still on disk takes seconds and downloads nothing.',
          },
          {
            title: 'Newer versions resume automatically',
            body: 'When a newer release ships, automatic updates pick up again while keeping your last working version as the rollback target. Automatic updates never downgrade to an older version number.',
          },
        ],
        callout: {
          tone: 'status',
          title: 'Built vs. planned',
          body: 'Rollback tracking and version ordering are built into the OS update command and verified on every build (`D185`). The Settings warning screen, optional crash reporting, and error-signature matching are planned.',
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
    summary: '15-minute local btrfs snapshots and automatic encrypted restic backups to USB drives or S3.',
    lead: '{brand} pairs automatic 15-minute local snapshots with encrypted off-machine backups. You can pull back a single deleted file, rewind one app’s data, or restore your entire account onto a new computer.',
    status: 'planned',
    statusNote: 'Local 15-minute btrfs snapshots (`D115`, `D126`) and encrypted restic off-machine backups (`D100`, `D116`) are decided launch features currently in development.',
    rfds: ['D115', 'D126', 'D100', 'D116'],
    sections: [
      {
        id: 'one-rule-for-history-and-backup',
        title: 'One rule: what has history gets backed up',
        paragraphs: [
          'Inside your encrypted home volume, `user/`, `apps/`, and `config/` are separate btrfs subvolumes. Taking a read-only snapshot shares unchanged data blocks on disk and finishes quickly.',
          'Off-machine backups read directly from those frozen snapshots, so there is only one exclusion list to learn. Your documents, durable app data (`apps/<app>/data/`), and settings are backed up. App caches (`cache/`, `tmp/`), downloadable Flatpak runtimes, and the OS image are skipped because they can be redownloaded.',
        ],
        rfds: ['D100', 'D115'],
      },
      {
        id: 'local-and-off-machine-tiers',
        title: 'Local history and off-machine copies',
        paragraphs: [
          'Local snapshots keep 14 days of tiered history right on your SSD for quick undo (`D115`, `D126`). Off-machine backups protect you if the laptop is lost or broken (`D100`, `D116`), using `restic` with client-side encryption and deduplication.',
        ],
        diagram: 'retention-timeline',
        keyPoints: [
          {
            title: 'Encrypted before leaving your machine',
            body: 'Each user has a separate encrypted repository. Multiple people can share one USB backup drive, and nobody (not even an administrator) can read another person’s backup.',
          },
          {
            title: 'Works on USB drives and S3 storage',
            body: 'Both external drives and S3-compatible buckets use the same restic format at launch. If you unplug a drive or close the lid mid-backup, the next run resumes from the chunks already uploaded.',
          },
          {
            title: 'Snapshots yield when disk space is tight',
            body: 'Old local snapshots thin out during idle time and drop early if free space runs low, so history never blocks you from saving a file.',
          },
        ],
        rfds: ['D115', 'D126', 'D100', 'D116'],
      },
      {
        id: 'restoring-anything',
        title: 'Restoring one file, one app, or a whole account',
        paragraphs: [
          'The planned Versions view in Files merges local snapshots and off-machine backups into a single timeline. You pick the timestamp you want without hunting through drives.',
          'You can roll back one app’s `apps/<app>/data/` folder to Tuesday without touching other files. On a new or reset machine, first-time setup offers "Restore from a backup": connect your drive or cloud bucket, enter your password or recovery key, and your files and settings come back while your apps redownload in the background.',
        ],
        callout: {
          tone: 'status',
          title: 'Launch feature in development',
          body: 'Btrfs snapshot proofs are measured and the retention and restic backup designs are decided (`D100`, `D115`, `D116`, `D126`). The background daemons and Files Versions UI are still being built.',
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
    summary: 'No host shell on product images, Administrator Dev Mode, rootless Podman per person, and linked code editors.',
    lead: 'Development toolchains, compilers, and language runtimes do not go onto the host OS. On {brand}, every dev environment runs in a rootless container scoped to your account.',
    status: 'in-development',
    statusNote: 'Rootless Podman per person and container isolation checks run in base builds. Administrator Dev Mode, editor linking UI, and the multi-env Terminal are decided and still being built.',
    rfds: ['D502', 'D420', 'D400', 'D409'],
    sections: [
      {
        id: 'no-host-terminal',
        title: 'Why product images have no host terminal',
        paragraphs: [
          'A product install of {brand} ships no shell into the host operating system (`D502`). Keeping ad-hoc shells off the host preserves OS integrity (`D102`) and keeps the sandbox line intact (`D413`).',
          'Only development images used to build the OS itself include a host shell. On product installs, the built-in Terminal opens into your development containers.',
        ],
        rfds: ['D502'],
      },
      {
        id: 'dev-mode-and-podman',
        title: 'Administrator Dev Mode and rootless Podman',
        paragraphs: [
          'Dev Environments live in Settings and stay hidden until an administrator turns on Dev Mode (`D420`). Turning it on creates a default environment for your account automatically.',
          'Underneath, each account gets rootless Podman (`D400`):',
        ],
        diagram: 'container-bridge',
        keyPoints: [
          {
            title: 'Docker commands and Compose work unchanged',
            body: 'Podman exposes a per-user Docker-compatible API socket, so `docker`, Compose files, and dev containers work as expected against any registry you specify.',
          },
          {
            title: 'Per-account storage and opt-in GPU access',
            body: 'Container images live inside your encrypted folder and disappear if the account is deleted. A GPU can be passed into a container via standard CDI when requested, never by default.',
          },
          {
            title: 'One terminal across multiple environments',
            body: 'Each environment is designed to expose a Rex-protocol server (`D420`, `D502`), letting one built-in Terminal attach to multiple environments without opening a separate window per project.',
          },
        ],
        rfds: ['D400', 'D420', 'D502'],
      },
      {
        id: 'linking-editors',
        title: 'Linking sandboxed editors to an environment',
        paragraphs: [
          'A code editor installed from Flathub stays inside its Flatpak sandbox and cannot run arbitrary host commands (`D190`). To work on a project, you link the editor to a specific dev environment (`D409`, `D420`).',
          'When you link an editor to an environment called `work`, the OS exposes only `work`’s container engine to that editor and routes any host command the editor requests inside `work`. The editor gets your compilers, debuggers, and Docker socket for that project, while the host OS and your other folders stay off limits.',
        ],
        callout: {
          tone: 'status',
          title: 'Built vs. in progress',
          body: 'Rootless Podman, per-user subordinate IDs, and per-environment container isolation checks work in base builds (`D400`, `D409`). The Dev Mode settings UI, editor-linking controls, and multi-environment Terminal (`D420`, `D502`) are decided and not yet built.',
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
    summary: 'Opt-in agents in isolated environments, the proposed 7-tool OS app interface, visible in-use marks, and snapshot undo.',
    lead: 'AI agents on {brand} run only when you start them. Each agent works in an isolated environment with explicit per-app consent, a visible indicator whenever it touches an app, one panic stop, and filesystem snapshot undo.',
    status: 'proposal',
    statusNote: 'Agent isolation and snapshot undo (`D4`–`D6`, `D37`, `D38`) are decided. The 7-tool OS interface (spec 38) is a proposal tested in an early trial; the Agent Manager app is planned.',
    rfds: ['D4', 'D5', 'D6', 'D37', 'D38'],
    sections: [
      {
        id: 'isolated-agent-environments',
        title: 'Isolated environments for opt-in agents',
        paragraphs: [
          'Each agent runs inside its own closed environment with a virtual, software-rendered invisible desktop (`D4`, `D5`), managed through a planned Agent Manager app supporting harnesses such as Claude Code, Codex, and Antigravity (`D6`).',
          'By default, an agent can reach the `user/` files you assign to it, while your system `config/` and other apps’ data remain blocked unless you grant specific access.',
        ],
        rfds: ['D4', 'D5', 'D6'],
      },
      {
        id: 'unified-app-interface',
        title: 'One OS interface for every app (proposed)',
        paragraphs: [
          'Under our proposed design (`specs/38-agents-use-apps.md`), apps do not build separate MCP servers and agents do not rely on fragile screen-scraping. The operating system exposes one standard interface for every app.',
          'Each first-party app declares a short table of actions and readings beside its keyboard shortcuts, tagging what a mistake would cost. Every agent sees the same seven system tools. For apps that declare nothing, the OS exposes a numbered list of window controls through accessibility.',
        ],
        diagram: 'agent-safety',
        keyPoints: [
          {
            title: 'Consent, in-use marks, and one panic stop',
            body: 'The OS asks before an agent touches an app for the first time. While the agent works, a visible mark stays on screen, every action is logged, and one control stops it immediately.',
          },
          {
            title: 'Independent selection and standard Undo',
            body: 'Agents act on named items without moving your cursor or altering your selection. Their edits go into the app’s regular Undo stack.',
          },
          {
            title: 'Hard limits against prompt injection',
            body: 'No UI permission dialog can stop malicious text inside an email or web page from tricking an agent. Text written by others is tagged clearly, external actions always prompt again, and cutting network access is the only hard stop against data exfiltration.',
          },
        ],
        callout: {
          tone: 'status',
          title: 'Early trial status',
          body: 'Using one system interface is decided. The 7-tool design in `specs/38-agents-use-apps.md` is a proposal validated in an initial trial (an isolated client running 24 checks against a declared app plus four unmodified apps) and is not yet shipped.',
        },
        rfds: ['D4', 'D5'],
      },
      {
        id: 'continuous-snapshot-undo',
        title: 'Undoing agent changes with snapshots',
        paragraphs: [
          'Agents edit your live files directly (`D38`), so your editor and preview servers see updates immediately. Continuous btrfs snapshots (`D37`) combined with kernel-level process tracking record which agent task touched which file.',
          'Choosing "Undo this task" restores only the files that task changed from the snapshot taken before it started. If you edited one of those files afterward, your copy stays intact and the agent’s before-version is offered beside it.',
        ],
        callout: {
          tone: 'caution',
          title: 'What snapshots cannot undo',
          body: 'Snapshots reverse local file edits and deletions, but they cannot unsend an email, take back a pushed commit, or undo a remote API call. External actions (`reachesOthers`), network allowlists, and credential controls handle everything that leaves the machine.',
        },
        rfds: ['D37', 'D38'],
      },
    ],
  },
]
