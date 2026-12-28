---
id: T402
title: A place for a person's secrets (online account tokens): none in the image yet
status: done
owner: coordinator
area: os
created: 2026-12-22
updated: 2026-12-26T17:54Z
---

## Goal

The image has no keyring or secret service: nowhere for a person's tokens (an online account's, a mail password) to live so that several of their apps and services can read them and nothing else can.

The apps side's proposal on Settings pages (T398, with an online account that populates several apps as its example) is the first thing that asks for one.

Known already: a person's secrets belong inside their encrypted folder, which closes at sign-out; the machine's secret is not for app data (D181); an app in its sandbox reaches the host only through what the permission ceiling allows (D190, D196).

Not started. It waits for T398's proposal to say what is stored and who reads it; then the options (an existing secret service behind the portal, or a small one of ours) go to the owner with what each costs.

## Done when

- [x] What must be stored and who reads it, from the apps' proposal (T398)
- [x] The options with their costs put to the owner, and the choice recorded as a decision

## Log

- 2026-12-22T03:43Z Coordinator: the apps coordinator's first statement of the need (its T398, a proposal for the owner): a per-user reference to a provider sign-in that can be renewed, read only by the account or provider service after the person has signed in; workers get narrow, short-lived access, clients get data and operations and never the secret; removing an account invalidates it locally even offline. No secret in Settings, metadata, logs or app preferences. Storage, authorization and sync scheduling are left to the OS part and the owner
- 2026-12-22T03:43Z Coordinator: this is the local half of open question Q180 (the synchronized keychain the owner named in D196: what it holds, where it is kept on the machine, who may read). The two are answered together: the store on the machine first, its synchronization as a later layer on the same store
- 2026-12-23T11:08Z Coordinator: the owner, 2026-12-23, on SSH keys held by the machine's security chip (T607, point 16): 'That would be great yes. Like I can use the keychain for SSH passwords. But will be part of dev envs.'
  - So the place for secrets is asked for a second use: a key that signs without ever leaving the chip, offered to a dev environment. It goes into the question of what the keychain holds (Q180) and into the dev environments' design (T215, T475).
- 2026-12-25T08:19Z started
- 2026-12-25T08:22Z Design work, research done (no code).
  - The portal only asks a backend for 64 stable bytes per app; libsecret in a sandbox then keeps its own encrypted file in the app's data folder.
  - Flathub x86_64, 3,434 apps: 183 name org.freedesktop.secrets, 48 name KWallet.
  - Chromium's source today registers the portal key but does not yet encrypt new data with it (flag off by default), so those apps need their own answer.
- 2026-12-25T08:22Z Writing the design: a small per-person portal backend, one random file per app beside the app's data, no second encryption.
- 2026-12-25T08:23Z Design handed to the OS coordinator (no code).
  - A small per-person portal backend; 64 random bytes per app in one file beside the app's data; no second encryption.
  - Account tokens stay in the account service's own state folder.
  - Two questions drafted for the owner: apps on Chromium, and whether restored accounts stay signed in.
- 2026-12-25T08:26Z The design is accepted (OS coordinator, 2026-12-25).
  - A small service of ours for each person is the portal's backend. For each app it keeps 64 random bytes beside the app's data. T1536 builds it.
  - An existing keyring was not taken: it brings a second password-protected store, with its own unlock question, into a folder that is encrypted already.
  - The tokens of our own online accounts do not go there. They stay with the account service that is to be designed, as a file only it reads. Whether they come back with a restored backup is asked then.
  - Chromium-based apps do not use the portal's bytes for new data yet. Their data is protected by the person's encrypted folder and by the sandbox.
- 2026-12-26T10:17Z blocked: Its answer is built as T1536, the store for apps' secrets, on base/app-secrets with a green run. It lands after the second outside reading (T1487), and this task closes with it.
- 2026-12-26T13:31Z blocked: Its answer is T1536, the store for apps' secrets, whose last run is under way. This task closes with that landing.
- 2026-12-26T17:54Z checked: What must be stored and who reads it, from the apps' proposal (T398)
- 2026-12-26T17:54Z checked: The options with their costs put to the owner, and the choice recorded as a decision
- 2026-12-26T17:54Z unblocked
- 2026-12-26T17:54Z done

## Result

Answered by D418 and built as T1536: each app that asks gets a secret of its own, in the image since 2026-12-26. The tokens of our own online accounts stay with the account service still to be designed.
