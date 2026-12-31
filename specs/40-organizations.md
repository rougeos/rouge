# 40. Computers of a company or a school

**Status: the goal ([D433](../decisions/D433-organizations-set-up-and-manage-computers-easily.md)), the four aims of section 4 and the choices of section 7 are decided ([D458](../decisions/D458-organizations-what-comes-first.md), 2026-12-28). The rest is research and a proposal (T1898). Nothing is built.**

It is about computers that belong to the organization and are managed whole. A person's own computer with a part of it for work is not planned for now (the owner, 2026-12-28).

## 1. The goal

The owner, 2026-12-27:

> "Part of the vision: super easy enterprise/school provisioning and management. Things like creating USB keys for install that are pre-linked to an org. Locking down some features. Preconfiguring SSO/passkeys at the system level so that the user is already authenticated in all websites, etc. Let's do some research on what people find lacking in Microsoft/Apple solutions today, and zero in on that."

The same day, on who it is for first (T1665, about the pages of the public site):

> "I actually think for organizations, and particularly schools or orgs with less technical people: with an almost 0 phishing risk (thanks to making it impossible to run malware, and system-level passkey provisioning), it could be a big draw. Anything that would be a good fit for ChromeOS too, but here with actual native apps, great offline experience, gaming support."

Two parts of that are not there yet. That only the system's own programs run outside the sandbox is decided and not enforced ([D438](../decisions/D438-a-kernel-rule-of-ours-keeps-downloaded-programs-from-running.md)), and there is no passkey store.

## 2. What people lack today

From two web searches in late December 2026, not a survey. **High**: several separate places, some pages read. **Medium**: fewer places, or partly repaired. **Low**: search excerpts only.

| What people report | How sure |
| --- | --- |
| Changes take long to apply and nobody can tell what applied. Microsoft [has been speeding this up](https://techcommunity.microsoft.com/blog/microsoftintuneblog/intune%E2%80%99s-journey-to-faster-device-management/4574234); readers there still report gaps. | High |
| First setup of a computer stalls, often while apps install. | Medium |
| Price rises, and basic features behind extra licences. | Medium |
| Sign-in half works: repeated prompts, a computer password that drifts from the cloud one, lock-outs. | High |
| Keeping other makers' apps up to date is manual work or an extra product. | Low |
| Linux has no ready-made management. People glue several tools together. | Medium |
| A used or repaired computer still belongs to a former organization. | High |
| Locks hurt honest people: no admin rights, heavy security software, over-blocking in schools. | Medium |
| People distrust what their employer can see, and do not want to enrol their own device. | Medium |
| Work and personal accounts collide on one device. | Medium |
| Schools: lists of pupils and classes do not stay in step. | Low |
| Schools: knowing who has which computer, and shared computers that clean themselves. | Low |
| Service providers repeat work in one console per customer. | Medium |

In people's words:

- "I've wasted hours missing what is or is not going on" (a [comment on management reporting](https://techcommunity.microsoft.com/blog/microsoftintuneblog/intune%E2%80%99s-journey-to-faster-device-management/4574234), December 2026).
- "Aren't we going to have an ever growing number of devices with stale Autopilot registrations waiting to be removed ?" ([a used laptop](https://techcommunity.microsoft.com/discussions/windows11/second-hand-laptop-stuck-in-previous-owners-windows-autopilot-tenant-%E2%80%93-how-to-re/4554044), September 2026).
- "Students now have to log out of the Managed Account and log into their personal account every time" ([a school administrator](https://community.jamf.com/general-discussions-2/managed-apple-accounts-no-longer-allow-a-separate-personal-app-store-account-apple-school-manager-jamf-school-58575), July 2026).
- "you should never ever MDM enroll your personal phone with a work BYOD policy." ([a discussion comment](https://news.ycombinator.com/item?id=45302005)).

## 3. The three things the owner named

### 3.1 An install stick that belongs to an organization

What exists:

- Windows can take [a small file](https://learn.microsoft.com/en-us/autopilot/existing-devices) naming the organization. A person still signs in.
- Windows also has [packages that enrol a computer with no person](https://learn.microsoft.com/en-us/intune/device-enrollment/windows/create-bulk-package). They hold a token that expires and can be revoked. A password on the package is optional.
- ChromeOS Flex can [build the token into the installer](https://support.google.com/chromeosflex/answer/15681456), so a computer enrols with no sign-in.
- Apple has no such stick. Automatic enrolment [depends on buying from Apple or an authorised reseller](https://www.apple.com/au/newsroom/2026/03/introducing-apple-business/); other ways involve hand work.

Proposed: **the stick carries a pointer, not a key.** It holds the organization's address and public key. The right to join comes from a person who signs in, or from an administrator who approves the computer. A lost stick then gives away only the organization's name and address.

[D178](../decisions/D178-nothing-from-outside-the-signed-image.md) stands in the way: nothing from outside the signed image may set up a computer. It needs a new decision that amends it: the installer and the enrolment service may read one organization file as plain data, never as a system credential, and may act on it only after showing the person whose computer this will be. A signature alone proves little, since anyone can make a key.

### 3.2 Locking features

The ten locks we judge most used. Our judgement, not a measured ranking.

| Lock | Trouble it causes | What we have |
| --- | --- | --- |
| Only approved apps, no admin rights | Hard on developers | Unchangeable image; sandboxed apps |
| Screen lock, password rules | Lock-outs | No rules yet |
| Disk encryption, recovery key held by the organization | Recovery prompts | Encrypted folders and recovery key ([D120](../decisions/D120-tpm-bound-user-folders.md)); the organization holds nothing |
| Updates forced by a date | Restarts, lost work | Whole-image updates; no organization control |
| USB storage blocked | Exceptions | Nothing |
| Browser extension list, no private windows | Over-blocking | Our browser is not built |
| Web filtering | Over-blocking, privacy at home | Nothing |
| No personal accounts | Gets in the way of home use | Nothing |
| Camera, screen capture, sharing | Breaks calls | Camera and microphone use is always shown |
| No reset, no developer mode | Developers blocked | Only administrators reset or turn on dev mode |

Two limits on "approved apps only":

- **Dev mode is the hole.** Inside a development container a person can run any program. The lock must be able to switch dev mode off.
- [D413](../decisions/D413-nothing-runs-outside-the-sandbox-but-our-own.md) (nothing runs outside the sandbox but the system's own programs) is **decided but not enforced yet**.

### 3.3 Signed in to websites after signing in to the computer

How others do it:

- **Windows with Entra:** sign-in yields a [long-lived token](https://learn.microsoft.com/en-us/entra/identity/devices/concept-primary-refresh-token), tied to the security chip, that browsers use.
- **macOS:** [Platform SSO](https://support.apple.com/guide/deployment/platform-sso-for-mac-dep7bbb05313/web) registers a key in the security chip. The sign-in provider must ship an app, and a management service must configure it.
- **ChromeOS:** a Google account sign-in is the web sign-in. For other providers, the login page's [cookies are carried into the session](https://support.google.com/chrome/a/answer/6060880?hl=en).

What Linux has:

- Microsoft's [sign-on for Linux](https://learn.microsoft.com/en-us/entra/identity/devices/sso-linux): Ubuntu and Red Hat on x86. Conditional access for websites works in Edge only, and the token [is not tied to the chip](https://learn.microsoft.com/en-us/entra/identity/devices/concept-primary-refresh-token).
- [Himmelblau](https://heise.de/-11200189), an open-source bridge to Entra, offers browser sign-on and device compliance. We have not tested it and found no statement that Microsoft supports it.
- Ubuntu's [authd](https://ubuntu.com/docs/authd/stable-docs/howto/configure-authd/) signs a person in to the computer with Entra, Google or Keycloak. Its page mentions no web sign-on.
- Okta has [an agent for phishing-resistant web sign-in](https://support.okta.com/help/s/article/okta-fast-pass-on-linux-desktops), new in 2026, for Ubuntu.
- Kerberos works in browsers once configured. There is no built-in passkey store (low).

Open standards: OpenID Connect, SAML, WebAuthn (passkeys), SCIM (a provider creates and removes accounts), Kerberos, and 802.1X for Wi-Fi and wired networks. Cookies bound to the device (DBSC) are being standardised; Chrome [ships them on Windows](https://workspaceupdates.googleblog.com/2026/05/prevent-account-takeovers-with-DBSC-now-generally-available-in-the-Chrome-browser-for-Windows.html), and we found nothing for Linux.

**Possible from the first day, with no partnership** (each still has to be built):

- Signing in to the computer with an OpenID Connect provider, once the customer registers us.
- Carrying that sign-in's session into the person's browser, as ChromeOS does. How long it lasts is the provider's choice.
- A passkey store of our own, tied to the security chip.
- Kerberos, 802.1X, USB security keys.

**Needs someone else's software or agreement:** telling Entra, Okta or Google that this is a healthy company computer. Companies that require that will not let our computers in without it.

For our browser: others' Chromium builds [cannot use Google's account sync](https://chromium.googlesource.com/chromium/src/+/HEAD/docs/api_keys.md).

## 4. Four gaps to aim at (decided, D458; the details are proposals)

### 4.1 Ready in minutes, from a stick with no secret

- **Administrator:** names the organization and its sign-in provider, picks apps and Wi-Fi, makes the stick, installs, and approves any computer nobody signed in to.
- **Person:** is told "this computer will belong to X" and what X can do, signs in, and finds apps and Wi-Fi there.
- **First version:** the organization file and sign-in at first start. No unattended joining. Company Wi-Fi secrets do not go on the stick beyond a limited network for joining.

### 4.2 One readable set of rules, with a true report

- **Administrator:** turns on locks on one page, reads what will change, publishes, sees each computer as applied, waiting or refused, and can go back a version.
- **Person:** a locked setting says who locked it.
- **First version:** six locks (approved apps, dev mode, screen lock, update deadline, USB storage, and browser extensions once there is a browser), plus remote lock and wipe.

### 4.3 Management the person can see

- **Administrator:** needs to mark nothing: every computer that joined is the organization's, and the rules apply to all of it.
- **Person:** a page "What your organization can see and do", made from the rules, a log, and a personal account it cannot read.
- **First version:** the page and the log, and no way at all to read files or browsing.

### 4.4 Sign in once

- **Administrator:** registers us with the sign-in provider and chooses who may sign in.
- **Person:** signs in with the work account and second factor, sets a local password or PIN, and is signed in to company websites.
- **First version:** sign-in at account creation and the session handed to the browser. The local password is not synced with the cloud one.

## 5. What it asks of the base

- An enrolment service, a place in the machine area for the organization, and an identity for the computer held in the security chip.
- A signed rules file and one service that applies it and reports, with hooks in settings, app installation, permissions, USB, dev mode and updates.
- Web sign-in on the setup and sign-in screens, account records that hold an outside identity, and offline unlock.
- A passkey store, and a browser that receives the session.
- The organization's own certificates, in the same place as those that an administrator adds by hand (D573, T2401). Company Wi-Fi certificates and their setup screen. Apps carried on the stick.

Already helping: the signed image, whole-system updates that fall back if they fail to start, a separately encrypted folder per person, machine-wide Wi-Fi, and an installer that needs no network.

## 6. What we do not do at first (proposed)

Match Group Policy setting for setting; manage Windows, Macs or phones; promise Entra compliance through reverse-engineered protocols; sync passwords with the cloud; watch screens or read files remotely; build a many-customer console for service providers; or lock hardware so that a used computer stays stuck.

## 7. The five choices

Decided by the owner on 2026-12-28, each as recommended here (D458).

1. **Our own management service, existing ones, or both, and in which order?** Recommendation: both, ours first: small, open, self-hostable, with a published format. Add an existing open-source tool such as Fleet after the first customers ask. Do not imitate Microsoft's or Apple's protocols.
2. **Who is the first organization we build for?** Recommendation: small companies that sign in with Google, Entra or Okta and do not require "compliant devices". Schools later.
3. **May other companies' required programs (identity agents, security software) run as part of our system?** Today they cannot (D413). Recommendation: not in the first version; later case by case, inside our signed image, by agreement with the maker.
4. **Can an organization get into a person's encrypted folder?** Recommendation: for work accounts only, with a recovery key the organization holds, and the screen says so. Never for personal accounts.
5. **May an organization's computer contact it before anyone signs in?** This changes [D113](../decisions/D113-before-sign-in.md). Recommendation: yes, only on enrolled computers, for a short fixed list.

**Open since then:** folders that are synced with a cloud service, which the owner imagines for some organizations. Files synced to a service of the organization can be read there, so the page of 4.3 has to say so when it is on. And whether such a computer has room for a personal account, as a rule the organization sets. And which sources of apps it knows: the owner says it might be Rouge's own alone, or that and Flatport ([D459](../decisions/D459-three-sources-of-apps-in-one-order.md)).

## 8. Limits of the research

Nothing was tried on a real management console. Much of what administrators say was seen only in search excerpts, and several sources sell management tools.
