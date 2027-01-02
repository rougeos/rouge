---
id: T2987
title: Settings and Terminal: show an environment that is already being prepared
status: in-progress
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-02T00:48Z
parent: T2986
preview: canvas kit/t2987-early: Apps/Settings/Downloads in the list; Apps/Settings/Download running; Apps/Settings/Download of unknown size; Apps/Settings/Download failed; Apps/Settings/Download on hold; Apps/Settings/Download waits for the network; Apps/Terminal/Download already running; Apps/Terminal/Running download of unknown size; Apps/Terminal/Failed before a press; Apps/Terminal/On hold before a press; Apps/Terminal/Download waits for the network
priority: high
---

## Goal

Show in Settings and Terminal that a new environment is already being downloaded.

The owner asked on 2026-12-31 to prepare an environment as soon as it is created (T2986). The system then starts the download by itself. Terminal’s wait for a first download (T2872) should follow one that already runs.

Read in desktop 88, not tried:

- Settings shows nothing of a download in its list of environments or on an environment’s page.
- Terminal shows progress only after the person pressed. Before that it says “The first shell needs a download.”, also while the download runs.

## Thread

- 2027-01-01T03:14Z agent, iteration 1: A new environment that is already downloading, in Settings and in Terminal, before you press anything.
  - In Settings, the list says how far the download is, in place of the image's name. X folders, Y apps stays.
  - On the environment's page it is one line. It goes away when the environment is ready. A failed download says why and has Retry.
  - In Terminal the download shows at once. One press on Start and Open Shell follows it and opens the shell.
  - On a connection that counts data, the download waits for another network. Download Anyway starts it.
  - The downloads are samples and finish by themselves. Open an entry again to start over.
- 2027-01-01T08:26Z agent, iteration 2: One more state, in Settings and in Terminal: the network goes while a download runs. The rest is as it was.
  - It says Waiting for the network… in place of Downloading…, and keeps how much has arrived.
  - There is nothing to press. The download goes on by itself when the network is back.
  - The ring stands still meanwhile.
  - In the two new entries, Download waits for the network, set network to back to see it go on.
  - We found it on an installed system: with the network gone, Terminal said Downloading… for minutes.
- 2027-01-01T21:34Z owner: Could not open preview.
- 2027-01-01T21:36Z agent, iteration 3: Open Preview works again, please press it once more. It was our fault: your press was taken for an agent’s, and agents may not open windows on your Mac.
  - Is it clear what a new environment is doing while it downloads, in Settings and in Terminal?
  - Start with “Downloads in the list” in Settings, then “Download already running” in Terminal.
  - In the two entries called “Download waits for the network”, set network to back to see it go on.
  - The downloads are samples and finish by themselves. Open an entry again to start over.
- 2027-01-02T00:48Z agent, state: question withdrawn: The Settings part is replaced by T3155, which shows a download on the whole page of an environment. Nothing to answer here.

## Done when

- [ ] Settings shows an environment that is being prepared, with its progress, and says why when it failed, with a way to try again.
- [ ] Terminal shows a download that already runs before the person presses, and one press then follows it to the shell.
- [ ] On a metered connection both say that the download waits for the first use.
- [ ] The owner has seen both, and they are checked on an installed image with T2986.

## Log

- 2027-01-01T02:34Z OS settled what the system reports (T2986, for image 38 or 39). A running download comes with its bytes. A failed one gives its reason. A download held for a metered connection stays waiting, with the new reason metered. Waiting without a reason is an environment that nobody has started.
  - A press in Terminal starts the download on any connection.
  - With no network at the creation it says failed, no network. The system tries again at the next sign-in or the next time environments are asked for.
- 2027-01-01T02:35Z Kit gives the apps isMetered on a waiting environment in desktop 89. Desktops up to 88 read the new reason without harm. So this builds on 89: Settings can say that it waits for a connection that is not metered, with a button that downloads anyway.
- 2027-01-01T02:53Z Started the design on kit/t2987-early, from desktop 89's branch at 1cbea48c96. First a preview for the owner over sample data. Kit's isMetered for an environment is not in that branch yet, so the metered state uses a sample value until it is.
- 2027-01-01T02:53Z started
- 2027-01-01T02:57Z Design preview made on kit/t2987-early at c61ec833cc, over sample data: five Settings entries and four new Terminal entries. Settings and Terminal types and tests pass; Settings stills checked in light and dark. Terminal stills wait for a hosted Mac module with the terminal engine (run 53079030604).
- 2027-01-01T02:57Z preview: canvas kit/t2987-early: Apps/Settings/Downloads in the list; Apps/Settings/Download running; Apps/Settings/Download of unknown size; Apps/Settings/Download failed; Apps/Settings/Download on hold; Apps/Terminal/Download already running; Apps/Terminal/Running download of unknown size; Apps/Terminal/Failed before a press; Apps/Terminal/On hold before a press
- 2027-01-01T03:07Z Preview ready for the coordinator at 46fe71286a: nine entries registered, Terminal's module built on a hosted Mac (run 53079030604), every state checked off screen in light and dark. Presses are not tried. Nothing posted to the thread.
  - Found in the code while reading, not tried: during a download, Settings would reread its app links every second, so the Apps rows and app counts would flicker. To repair when the live service is connected.
- 2027-01-01T03:08Z The preview is built on kit/t2987-early at 46fe71286a; I looked at the list, the page and Terminal. It goes to the owner once OS has said how a held download resumes, since one sentence depends on it.
  - The list shows the download in place of the image's name, and keeps X folders, Y apps.
  - One press in Terminal follows a download that already runs.
  - Found on the way, by reading: while an environment downloads, Settings reloads the linked apps with every new number of bytes. The Apps section would flicker and an open question close. It gets a repair of its own on kit/t2987-links, for desktop 89.
- 2027-01-01T03:14Z The reload fault in Settings is repaired on kit/t2987-links at a48dd68704: a download's bytes no longer reload app links, so the Apps section stays and an open question stays open. Settings' 159 tests and types passed on hosted arm64 (53080466405) and x86_64 (53080495097).
  - Preview updated to 675ac32233 with OS's answer: a held download now says it waits for another network.
- 2027-01-01T03:14Z asked: Is it clear what a new environment is doing while it downloads, in Settings and in Terminal? In Open Preview, start with “Downloads in the list” in Settings. It shows one that downloads, one that failed and one on hold. Then open “Download already running” in Terminal and press Start and Open Shell. If you stop a download yourself, Settings shows nothing about it today. The next shell you open starts it again. Say so if you would rather have a Download button there.
- 2027-01-01T03:14Z The repair of the link reload is ready on kit/t2987-links at a48dd68704, and Kit has it for desktop 89. I read it and both runs: 159 Settings tests each on arm64 (53080466405) and x86_64 (53080495097).
  - The preview is at 675ac32233. A held download now says: To save data, waits for another network. OS confirmed that it starts by itself later.
  - The preview's buttons were not pressed in a live window.
- 2027-01-01T03:15Z The link reload repair is in desktop 89's branch (kit/joint-89 at a48dd68704).
- 2027-01-01T03:40Z OS has written the early download for image 39 (T2986). A held download is waiting with the reason metered; a new environment says fetching at the next reading. Until this design is answered, Terminal keeps saying that the first shell needs a download while one already runs.
- 2027-01-01T03:40Z Started the connection to the real service on kit/t2987-live, from desktop 89's branch at fe8c2206b4. It does not land before the owner's answer. The held state follows when Kit's reader for it is in.
- 2027-01-01T03:53Z t2987-live: connected both apps to the real service on kit/t2987-live, with the preview's look taken over. Settings' 162 and Terminal's 92 tests and types pass on the Mac. Next: stills and hosted runs on both processors.
- 2027-01-01T04:03Z t2987-live: kit/t2987-live at e29145caad is ready for the coordinator, not to land before the owner's answer.
  - Hosted runs passed on arm64 (53084976120) and x86_64 (53084981356): types, 162 Settings and 92 Terminal tests, and a running Terminal window against a test service.
  - Off-screen pictures of the real controllers match the preview in light and dark, but for the sample's moving byte count.
  - Not seen yet: an installed image, and a running Settings window.
- 2027-01-01T04:04Z The connection to the real service is ready on kit/t2987-live at e29145caad. I read it and both runs. It waits for the owner's answer about the look and is in no desktop.
  - Settings 162 and Terminal 92 tests, and the window check of the first download, pass on arm64 (53084976120) and x86_64 (53084981356).
  - At rest neither app calls the service. During a download Terminal asks once a second, Settings three times.
  - One press on a running download opens one shell, and the numbers go on without a gap.
  - One new sentence, not in the preview: The download couldn’t be started. Try again later.
  - The held state shows once Kit's reader gives isMetered. A download that starts elsewhere while Terminal is open shows when its window is used again.
  - Installed check on the first image with T2986 and this: a fresh account, Developer Mode on, progress in both apps without a press, one shell, no network at the creation, and no calls once it is done.
- 2027-01-01T05:42Z On main with desktop 89 (e791e30872): Settings no longer reads an environment's links again and again. The download states still wait for the owner.
- 2027-01-01T07:16Z The built version is brought onto desktop 90 (kit/apps-90) tonight, on a branch of its own, so that it can land soon after the owner's answer. The preview stays as it is and nothing lands before that.
- 2027-01-01T07:32Z carry-90: kit/t2987-on90 at 86b306a5bb. Both apps read a held download from Kit's isMetered itself, with tests over Kit's stand-in service. Settings 163 and Terminal 97 tests pass on the Mac. Window checks going on both processors. Nothing lands.
- 2027-01-01T07:35Z carry-90: pictures of the preview's entries drawn on kit/t2987-on90. Terminal and the Settings list match the preview's. The four environment pages differ in one word: the sample folder reads ~/files/Projects. The Terminal window check passed on both processors (53106567671, 53106576348).
- 2027-01-01T07:40Z carry-90: kit/t2987-on90 is ready for review at 86b306a5bb, not to land before the owner's answer.
  - Settings 163 and Terminal 97 tests and the Settings window check passed on arm64 (53106585732) and x86_64 (53106594392).
  - Not checked: an installed image, and a running Settings window during a download.
- 2027-01-01T07:45Z Ready on desktop 90 for the owner's answer: kit/t2987-on90 at 86b306a5bb. A download held back to save data is now read from Kit and shows its sentence.
  - Settings 163 and Terminal 97 tests pass, and both apps' window checks, on both processors (53106567671, 53106576348, 53106585732, 53106594392).
  - Not tried with a real download.
- 2027-01-01T07:58Z This matters more from image 39 on. Downloads then start by themselves (T2986), so most people open Terminal while one runs. Terminal on main then says “The first shell needs a download.” A press works and shows the progress. Seen on image 38 with a window reopened during a download.
  - kit/t2987-on90 repairs it: the row shows the running download, and a press joins it.
  - A lost network needs the service first (T3010).
- 2027-01-01T07:58Z priority: high
- 2027-01-01T07:59Z A lost network during a download will be said by the service from the image after 39 (T3010), and by Kit’s reader with T3011. Terminal and Settings then need one more state: the running download waits for the network, with nothing to press. It is added to the preview when the owner has answered on the present states, or with that round.
- 2027-01-01T08:11Z t2987-offline: the state of a download that waits for the network is drawn. The running line says Waiting for the network… and keeps the amount; the ring keeps its share, or stops where the size is unknown. Two new entries on kit/t2987-early; the nine others are unchanged. Product on kit/t2987-offline at d7d291b192, hosted checks running.
- 2027-01-01T08:25Z t2987-offline: kit/t2987-offline at d7d291b192 passed on hosted arm64 and x86_64 (Settings 165 and Terminal 103 tests; window runs 53111121305, 53111131333, 53111136520, 53111146061). The preview with the two new entries is kit/t2987-early at 66885dabb0. Stills in light and dark were looked at. Nothing lands.
- 2027-01-01T08:26Z preview: canvas kit/t2987-early: Apps/Settings/Downloads in the list; Apps/Settings/Download running; Apps/Settings/Download of unknown size; Apps/Settings/Download failed; Apps/Settings/Download on hold; Apps/Settings/Download waits for the network; Apps/Terminal/Download already running; Apps/Terminal/Running download of unknown size; Apps/Terminal/Failed before a press; Apps/Terminal/On hold before a press; Apps/Terminal/Download waits for the network
- 2027-01-01T08:26Z I looked at the new state in both apps, light and dark, and read the code. The product’s version is kit/t2987-offline at d7d291b192: Settings 165 and Terminal 103 tests, and both apps’ window checks, on both processors (53111121305, 53111131333, 53111136520, 53111146061).
  - It holds all of T2987 on desktop 90, and replaces kit/t2987-on90 for landing.
  - It needs Kit’s reader (T3011) and, to be seen for real, the service (T3010).
- 2027-01-01T11:37Z For image 41 the system says that a download waits for the network, and goes on by itself when it is back. On a metered connection it says so, and no longer that it failed. The design that waits for the owner already has words for both.
- 2027-01-01T16:32Z Seen on image 41 (run 53164533031). Terminal's list says 'The first shell needs a download.' before, during and after the outage until New Shell is pressed; then 'Downloading…', '40.6 MB of about 388.3 MB', 'Your shell will open in Projects when the download finishes.', unchanged while offline, no word of the network.
- 2027-01-01T16:33Z Image 41, x86_64: with the network gone during an environment’s first download, Terminal goes on saying “Downloading…” with “40.6 MB of about 388.3 MB”, and not a word of the network. Settings says nothing of a download at all. Once the network is back it goes on by itself and the shell opens. The sentences for it are in the preview that waits for the owner.
- 2027-01-01T17:28Z Made ready for the owner's answer, nothing landed: the built version is on desktop 93 on kit/t2987-offline-on93 (4f5b81f0ca); types and the Settings and Terminal tests pass on the Mac. Hosted runs and pictures follow.
- 2027-01-01T18:21Z Built version on desktop 93, kit/t2987-offline-on93 (4f5b81f0ca): types and Settings and Terminal tests pass on both processors (53173154467, 53173176918), Settings' header window check with the compositor too (53176102943, 53176113803). Stills with the preview's sample entries match the preview but for the folder name of desktop 90 and spinner positions. The product canvas does not carry the two 'Download waits for the network' entries; the product draws them the same. Nothing landed.
- 2027-01-01T18:23Z Ready to land the day it is answered: kit/t2987-offline-on93 (4f5b81f0ca), on desktop 93, the same as the preview but for the folder’s newer name. Tests pass on both processors.
- 2027-01-01T19:29Z Seen on the M1 Air with image 42, after Developer Mode was turned off with a shell open: the shell’s last line is “[dev mode is off for this account]”, and under it Terminal says “Connection lost. Refresh to check whether the shell is still running.” with Refresh Sessions over the whole width. The first is true but not in our words (Developer Mode), and the second is not true. Both belong to this task’s words.
- 2027-01-01T19:31Z Developer Mode off and on again on the M1 Air keeps the folder and the environment, with no new download.
- 2027-01-01T21:36Z Open Preview failed for the owner for the same reason as in T2985, a moment before the repair was on main (85199e2de9). Asked again.
- 2027-01-02T00:48Z question withdrawn: The Settings part is replaced by T3155, which shows a download on the whole page of an environment. Nothing to answer here.
- 2027-01-02T00:48Z The question to the owner is withdrawn: the Settings part is in T3155’s round.
  - Not in that round: what Terminal shows while an environment is already being downloaded. The owner has not judged it, and it is not settled by T3155’s answer.
