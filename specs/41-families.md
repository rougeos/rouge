# 41. Families and parental controls

Status: **the goal ([D434](../decisions/D434-rich-parental-controls.md)), the four things to do well and the five choices under "Open" are decided ([D460](../decisions/D460-families-what-comes-first.md), 2026-12-28). The details are research and a proposal (T1899). Nothing is built.**

The owner added on the same day: our own browser keeps to the limits too, by kind of website and by time on a site such as YouTube, and apps can learn a person's age group.

## The goal

The owner, 2026-12-27:

> Also part of the vision: rich parental controls for non admin accounts. Also some research needed here. Maybe particularly on parents subreddits, to understand what parents lack today.

Here a **parent** is an administrator of the computer and a **child** is an account that is not one. Rules apply only where an administrator marks an account as a child's.

## What parents lack

Two searches in December 2026 read forum posts, news, release notes and surveys, some paid for by vendors. Parent subreddits and Mumsnet were seen only as search excerpts. The table does not show how common a complaint is.

How sure: **good** means both searches found it and at least one page was read; **fair** means several sources, mostly excerpts, or one search only; **weak** means excerpts from one search.

| What parents lack | How sure |
|---|---|
| Limits that keep working. They stop, reset or fail to reach the child's device | good |
| Controls that cannot be walked around through another app or browser | good |
| Web filters that neither block ordinary sites nor let adult ones through | good |
| School work that is not counted or locked as if it were play | good |
| Requests and approvals that arrive, work and do not pester all day | good |
| A yes for one time only, instead of unblocking an app for good | weak |
| One place to set rules, instead of one for each maker, app and device | good |
| Control of games and video at home on school-owned computers | fair |
| Some control over chat with strangers in games | fair |
| Two homes: more than one family or parent able to manage a child | fair |
| Each child their own list and time on a shared computer | weak |
| Rules that change in a way people expect at 13 or 18, and can be ended | weak |
| Developer tools for a child who codes, without ending all supervision | weak |
| Time earned by chores or homework | weak |
| Basic controls without a subscription | weak |
| Reports that are complete and correct | fair |

On Microsoft's forum one parent wrote that limits [had worked for months, then stopped](https://learn.microsoft.com/en-us/answers/questions/5917828/family-safety-no-longer-limiting-childs-time-and-s) (June 2026); another that the web filter [kept turning on and blocking the school browser](https://learn.microsoft.com/en-us/answers/questions/5816517/how-to-stop-microsoft-family-safety-from-blocking) (March 2026). In September 2026 Microsoft said [time accounting fixes were still coming](https://blogs.windows.com/windowsexperience/2026/09/08/listening-to-families-improving-microsoft-family/), and Apple released [redesigned controls](https://www.apple.com/uk/newsroom/2026/09/apples-new-child-safety-features-now-available/) whose effect on old complaints is not known.

In one [US survey](https://allaboutcookies.org/apple-google-parental-controls), paid for with a vendor, 53% of 2,013 parents said built-in controls are too easy to get around. Game consoles are often the counter-example: [Nintendo's controls](https://www.nintendo.com/us/mobile-apps/parental-controls/) have one app for two parents, a warning alarm and a monthly summary.

## What each sees

**The child** has a page, "Rules on this account": every rule, who set it, and what the parent can see. Time left is always visible, with warnings before it runs out. A blocked thing says why and offers "Ask".

**The parent** sets a child's account up in Settings: mark it as a child's, pick an age, accept or change the defaults. Later they see waiting requests and time per app. Proposed: controls are not a paid extra.

## Four things to do well

### A. Limits that hold

Bedtime and daily time, for each child account. At the end, a lock screen says why and offers "Ask for more". Open work is kept.

**First version:** bedtime and daily time on one computer, nothing online. A limit that lifts after a restart or update, counts a sleeping computer, or loses work blocks a release.

### B. Study is not play

Two groups of apps: always available, and those with an allowance, such as games and video. When the allowance ends, those apps close or are covered; school work stays.

**First version:** two groups set by hand, defaults from the Store's categories. In our own browser a site has a time too (D460). It still cannot tell a school video from another on the same site, and must say so.

### C. Nothing new without a yes

A child installs nothing alone. The request shows the app, its age rating and what it may do. For young children, the browser opens only approved sites.

**A yes can be for this once.** An answer is: no, yes this once, yes for today, or yes always. A single exception never has to unblock an app for good.

**First version:** approval at the computer. In our own browser, approved sites only for young children, and limits by kind of website (D460); where the list of kinds comes from is open. Other browsers are refused on a child account unless a parent allows one.

### D. Requests that are not a chore

One waiting request for each thing, with its state shown to the child, and no way to repeat it endlessly. Any administrator may answer, so two parents in one home both can. Each answer needs that administrator's password.

**First version:** answered at the computer only; from elsewhere needs an online account, later.

## Defaults by age

Our proposal, not a standard.

| Age | Default |
|---|---|
| under 8 | Only chosen apps and sites. Short sessions |
| 8 to 12 | New apps need a yes. Daily time and bedtime |
| 13 to 15 | Bedtime, and an allowance for games and video. Fewer approvals |
| 16 and 17 | Few rules, all visible |
| 18 | All rules end |

A change at 13, 16 or 18 is **announced** to child and parent beforehand. It **never locks anybody in**: rules do not tighten by themselves, the end at 18 needs no password or email, and an administrator can correct an age or end supervision at any time.

## What the design closes, and what it does not

In a [UK government survey](https://www.gov.uk/government/publications/childrens-circumvention-behaviours-online/childrens-circumvention-behaviours-online), 39% of children aged 11 to 17 had got past an online age check.

| Kind of weakness | State |
|---|---|
| A child makes another account or gains an administrator's rights | Closed: only administrators manage accounts (D112) |
| A program from outside the system and the sandbox | Closed once enforced. Decided ([D413](../decisions/D413-nothing-runs-outside-the-sandbox-but-our-own.md)), not enforced |
| Developer tools and containers | Closed while dev mode is off; only an administrator turns it on ([D420](../decisions/D420-dev-mode-and-host-commands.md)) |
| Removing and adding an app again | Closed if rules follow the app's ID |
| The clock or time zone | Open until a rule says a child cannot move what limits are counted on |
| The same content through another allowed app | Partly. App approval covers other browsers, not web views inside an allowed app |
| Network settings and tunnels | Not closed. Apps share the network, and VPN apps are meant to work |
| A parent's password that the child has learned | Not closed. A fingerprint helps |
| Another system on the same computer, or a reinstall | Not closed. Folders stay private; rules do not hold |
| Another device | Never closed |

Tell parents: controls hold on this computer, for this account.

## What we refuse to build

- Reading a child's messages or mail.
- Screenshots, screen streaming, keystroke logging.
- Lists of pages visited or searches made.
- Listening or watching through the microphone or camera.
- Anything the child cannot see is on.
- Location tracking, in a first version.
- Blocking emergency calls or pages where a child can get help.

Why: a [review of 40 studies](https://researchonline.lse.ac.uk/id/eprint/120219/) found mixed outcomes and little support for controls as a strategy on their own. A [2026 study of app reviews and interviews](https://www.technologyreview.com/2026/08/19/1141623/child-monitoring-apps-need-reboot/) reports that nearly one child in five felt watched or stripped of privacy. A child who needs help may be the one watched, and the danger may be at home.

Not at first (the owner's limits by kind of website may need a list, see D460): bought block lists, a phone app, purchases, school-managed computers.

## What it asks of the base

What exists or is decided: administrator and ordinary accounts ([spec 26](26-account-service.md)), sandboxed apps with known IDs ([spec 03](03-app-model.md)), our own desktop and lock screen, encrypted folders that no other account reads (D158). The account record knows only whether an account is an administrator.

Needed:

1. **Rules outside the child's reach**, changed only with an administrator's password.
2. **A check when an app starts.** Each account installs its own apps, so today a child can install anything in the catalog. A check in the Store is not enough.
3. **Time per app**, from the window in front and from idle and sleep, totalled by the system.
4. **A clock nobody can set**, so that a changed date or time zone moves no limit.
5. **Requests**, queued by the system and answered with the administrator's question ([D422](../decisions/D422-a-restart-with-someone-else-signed-in.md)).
6. **The permission dialog asks the parent**, not the child.

## Laws

**Not legal advice.** A lawyer should check before a public release.

- **California, AB 1043 and AB 1856.** From 2027-01-01 an operating system provider asks an age at account setup and gives apps an age bracket; older set-ups by 2027-07-01 ([summary](https://ailawsusa.com/protection/ca-ab1043-ab1856-digital-age-assurance-act/)).
  - **For a system whose source is open:** whoever distributes it under terms that permit copying, redistribution and modification is not a provider under the amended law. **Fairly sure, not certain:** the official text was not read; [EFF](https://www.eff.org/deeplinks/2026/05/one-step-forward-two-steps-back-cas-ab-1856-exempts-open-source-expands-age-gating) and [a mailing list post](http://www.mail-archive.com/freedos-devel@lists.sourceforge.net/msg18192.html) quote parts of it, and EFF calls it unclear for an open system inside a commercial product.
- **Colorado.** Similar duties from 2028-07-01; the [summary read](https://bhgrlaw.com/2026/08/colorados-age-attestation-law/) mentions no open-source exclusion.
- **Brazil, ECA Digital.** [In force since 2026-03-17](https://www.gov.br/anpd/pt-br/assuntos/eca-digital/eca-digital-english). It covers operating systems; the regulator looks first at app stores and proprietary systems.
- **United Kingdom.** The government [asked for nude-image blocking](https://www.gov.uk/government/news/new-plans-to-stop-children-taking-sharing-or-viewing-nude-images) on children's phones and tablets (June 2026) and said law could cover operating system providers.
- **European Union.** The KIDS Act is [a proposal](https://commission.europa.eu/news-and-media/news/eu-kids-act-helping-children-navigate-safer-online-world-2026-09-17_en) with age checks for online services and app stores. The announcement does not mention operating systems; their part was not checked.
- **Australia.** Since March 2026 [app stores must keep under-18s from 18+ apps](https://www.biometricupdate.com/202603/australia-expands-age-checks-to-ai-chatbots-app-stores-porn-sites-and-more).
- **United States, COPPA.** Our online services would need a parent's consent to collect data of children under 13.
- **GDPR, article 8.** Where consent is the basis, a parent gives it for [children under 16, or a lower age down to 13](https://gdpr-info.eu/art-8-gdpr/), by country.

## Open

The first five are decided by the owner on 2026-12-28, each as recommended here (D460).

1. **May a parent see only how long each app was used, never what was done in it?** Recommended: yes, and the child sees the same.
2. **Does the first version work with no online account, answered at the computer?** Recommended: yes, with rules that a later online account can carry.
3. **Do we start now on the age question that new laws ask of operating systems?** Recommended: yes, an age bracket kept on the computer, and a lawyer's view of California and Brazil.
4. **If a child forgets their password, may a parent hold the key that opens the child's folder?** An administrator cannot reset it today; only the recovery key helps. Recommended: yes under 13, said on the child's screen. It bends the rule that no account reads another's.
5. **Do we refuse hidden monitoring even when a parent asks?** Recommended: yes, and say so.

Also open, not solved here:

- **An administrator who sets a new password for somebody else,** beyond children under 13: asked in T2341.
- **The age groups, and how an app asks for one:** T2340.
- **A child who codes.** Dev mode for them is a real wish. Today it would step outside the rules above.
- Time earned by chores; one view over several computers.
