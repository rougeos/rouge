# Accounts, sources and adapters

## Direction from the owner

[D500](../decisions/D500-account-providers-and-protocol-adapters.md) refines [D92](../decisions/D092-the-starting-set-of-first-party-apps.md). Apple and Google each have an account package. Support multiple accounts per provider wherever possible. Mail uses reusable OS components for different protocols according to the configured accounts. Future adapters for our own services use the signed-in system account without asking the user to add another account.

[D503](../decisions/D503-offline-protocol-adapters.md) settles delivery of the shared adapters. They ship as signed Flatpaks with an offline baseline in the image. They use the same platform and framework extension as packaged apps ([D402](../decisions/D402-first-party-apps-shared-framework-own-platform.md), T245).

[D260](../decisions/D260-online-accounts-belong-to-the-system.md) settles who holds what (T1868). Online accounts belong to the system, which gives an adapter only what it needs when it runs. A service for the signed-in person keeps contacts and calendars. Mail, notes, photos and messages stay in their own app's library.

[D564](../decisions/D564-adapter-process-lifetime.md) settles process reuse (T2081). Keep a process for one app and one source until idle. It may retain data between calls. Each attempt gets a fresh channel. Mail uses separate processes for the Work and Personal mailboxes even when they share a provider.

The owner identified mail, file and calendar updates as cases where the adapter may need to stay connected in the background. Which sources need that, what counts as idle and how the person controls it are [open in Q547](adapter-access.md#background-updates).

The rest is a **proposal** for Q209. T405 covers the design. No adapter service has been built.

## One package, several accounts

A **provider** handles setup, sign-in and discovery. An **account** identifies one configured sign-in. A **source** is something an app opens, such as a mailbox, a photo library or a cloud drive. An **adapter** implements a set of operations for a source. Several providers can share the same protocol implementation.

Imagine a person who installs Google once and signs in twice. Their Settings choices might produce the following list. The example illustrates the model. Actual service support needs verification.

| Account | Sources enabled for this person | What the apps see |
| --- | --- | --- |
| System account | Personal notes, family photos | Notes and Photos can use these libraries without an additional sign-in. |
| Google · Work | Work mailbox, team calendar | Mail and Calendar each see the source they have permission to open. |
| Google · Personal | Personal mailbox, personal drive | Mail can combine both inboxes. Files shows one drive. |
| Apple · Personal | Family calendar | Calendar sees both calendars. Mail sees no Apple mailbox. |
| Local only | A private photo library on disk | Photos can open it without an account or a network connection. |

Within each system user, give each configured account a stable opaque ID. Give every source its own ID scoped to that account or to a local library. An item key includes the source. Labels, email addresses and package IDs are unsuitable as account keys. Reconnecting an existing account should verify its identity. A newly added account gets a fresh ID by default.

Keep credentials, grants, cursors, pending work and error state separate for every account. A unified inbox keeps the source on each message so a reply uses the intended sender. If a provider limits simultaneous sign-ins, explain the limit before changing anything. Never replace the first account silently.

## Connecting an app

1. **Discover.** The provider describes available sources and features to a per-user service in the OS image. [Settings](18-settings.md) lets the person enable each feature and grant each app access. Adding a second account grants no automatic rights to it.
2. **Select.** A controller watches the authorized sources for its domain, including status and supported operations. Mail might call `watchSources("mail")` and then `openMail(sourceId)`. A manually configured mailbox can use the same path.
3. **Resolve.** The service verifies the caller and its grant for the account, source and operation. It supplies a scoped connection to a compatible adapter. Mail can receive changes through one adapter and submit outgoing mail through another. Two accounts can share the same IMAP implementation. Another can use JMAP or a provider-specific API. These are examples, with no vendor mapping assumed.
4. **Operate.** The app calls a versioned interface for the domain. A mail session might offer `changes(cursor)`, `fetch(itemId)`, `apply(operationId, edit)` and `submit(operationId, message)`. Transfer only authorized data. The app never needs the account credential, a worker path or another app's database.
5. **Disconnect.** Check grants before dispatch and again before delivering a reply or error. Revocation invalidates the affected sessions immediately. Replacing a worker requires a new version check. Preserve pending work, confirm source continuity before resuming and reject late replies. A missing adapter pauses only the affected operations.

The [access proposal](adapter-access.md) binds each channel to a source, action and target. The system authenticates the exchange and supplies just the required fields. The worker gets no password, reusable credential, general network connection or access to another account or app's data. End the attempt on return, error, deadline, cancellation, crash, replacement, revocation or sign-out. A process that stays alive needs a new check and channel for its next attempt.

For [cross-platform clients](17-first-party-apps.md), keep these types independent of the transport. A host on another platform could supply the same operations without depending on a Rouge session.

## Our own services

Show our services under the signed-in system account. A local-only user should be able to sign in offline. When the user enables a service, use the account's service authorization and the same grant checks as for other sources. A disconnected service can request reauthorization in place. Disabling sync leaves local sign-in intact.

The [local account service](26-account-service.md) currently opens the encrypted user folder. A successful local login alone cannot authorize a remote request. Service provisioning, credentials (T402), [hosted sync](../decisions/D149-cloud-sync-for-apps.md) and [self-hosted deployments](../decisions/D150-self-hosted-server.md) still need design under Q148 and Q501. OS owns the local sign-in boundary. Losing access to a service must never lock the user out of local files. Self-hosting must work without routing through our service. A change of server must never redirect queued changes automatically.

## What each app owns

Share discovery, authorization, status, version negotiation and disconnect handling. Each domain defines its own operations, supported features and conflict rules.

| App | Source and examples of operations |
| --- | --- |
| Mail | Mailbox. Read changes, change flags, manage drafts, submit a message. |
| Calendar | Calendar. Edit an occurrence, handle recurrence exceptions, respond to an invitation. |
| Messages | Messaging account. Send a message, transfer attachments, observe delivery status. |
| Notes | Independent library. Save edits locally, synchronize revisions and resolve conflicts. |
| Photos | Independent library. Preserve originals and synchronize non-destructive edits separately. |
| Files | Cloud drive. List a folder, open an object, move it or upload a new revision. |
| [Video player](17-first-party-apps.md#video-player) | Proposed in T1685. Choose a Plex or Jellyfin library, browse movies and shows, and find an episode by season. Where to connect the server and whether to use a shared adapter are open. |
| Music | If chosen, search a catalog, manage playlists and start playback where allowed. The product choice remains open (Q207). |

For the Video player, try two servers with a library called Movies and a film with the same title and item number. Let the person distinguish the servers before choosing. If they switch accounts while the first library loads, a late reply must leave the new account’s list alone. Test that case again after disconnecting and reconnecting (T1685).

In [Files](16-files-app.md), cloud file adapters follow two paths (owner, 2026-12-28): they may belong to a configured system account (such as Apple or Google), or be exposed directly by an installed app in the manner of macOS File Provider extensions. A cached folder listing, downloaded bytes and an unsynced local edit have different lifetimes. A cloud item may have no local path. Protect dirty copies from eviction and preserve conflicting versions on reconnect. The app-exposed file provider contract, mounts, opening a file in another app, offline pinning and backup policy remain open.

## One click, even offline

Suppose the user marks message 42 as read in Work. Personal also contains a message 42.

1. Mail commits the Work flag and a durable pending operation together in its private SQLite database. The operation records its source, message key, desired value, sequence, operation ID and base revision. On rollback neither change survives.
2. [Live queries](10-reactive-data.md) refresh the combined inbox, Work inbox and unread count together before the next render (D70). Personal stays unchanged. The click waits for no network request or worker response.
3. When allowed, Mail asks the OS service to apply the edit. The adapter gets the Work message key, flag and relevant revision. Each retry gets its own channel, even when the durable operation ID stays the same. Mail applies accepted changes, acknowledgements and any cursor advancement in one transaction. An older reply cannot undo a later local edit. Reconcile uncertain sends before retrying to avoid sending twice.
4. With no window open, a session supervisor could activate a Mail worker for opted-in background work. That worker belongs to Mail and takes exclusive ownership of its writer until the UI reopens. The adapter can listen for updates without opening Mail's database. The user can see and stop the work. Installation alone starts no workers. If background work is disabled, pending edits wait for the next open. Stop workers before sign-out closes the user's folder.
5. If Work is removed, revoke its access, stop its work and let the user retain unsent drafts. Keep Personal running. Neither reinstallation nor a matching display name can transfer Work's pending edits to another account.

The alternative of giving adapters direct database access would require cross-process invalidation and coordination across schema changes. Keeping one writer per app preserves [the existing local commit path](10-reactive-data.md). The cost is a reliable handoff between foreground and background execution. Crash recovery during that handoff needs a test.

## Delivery and first proof

Keep the service that checks grants in the image. Check the selected adapter and its runtime against the signed deployment (T245). Test a new user offline, a newer per-user adapter, an image upgrade past that adapter and rollback (T288). Check the interface version before giving a worker an operation. The protocol list and the service interface are open.

OS work includes a restricted connection under the [service rules](../os/docs/service.md), the [permission ceiling](../os/docs/flatpak-ceiling.md) and [D451](../decisions/D451-the-list-of-what-a-sandboxed-app-may-reach.md). Background scheduling, battery and metered network limits remain open. T398 covers how the provider contributes a page to Settings independently of this choice.

First test two synthetic accounts from one provider with overlapping item IDs and one source from a second provider. Exercise the offline click, switch writers, update the adapter, revoke one account during a request and reconnect. Verify both the first frame and the persisted result after restart. Repeat with a local and a synchronized photo library to check that the shared interface has no dependency on mail.
