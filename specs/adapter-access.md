# What an adapter gets for one operation

## Decided

[D260](../decisions/D260-online-accounts-belong-to-the-system.md) puts online accounts in the system. An adapter receives only what it needs while it works. Mail owns its messages. A service for the signed-in person owns the calendars and contacts that several apps use. Each writer controls its own storage ([D259](../decisions/D259-an-apps-database-is-its-own.md)).

[D564](../decisions/D564-adapter-process-lifetime.md) settles Q544 (T2081). Keep a process for one app and source until idle. Mail can use the same process for successive pages of Work mail. Personal uses a separate process. A second app also gets its own process, even for Work.

Each attempt gets a fresh channel. The process may remember data from previous calls. Closing the first channel ends the first attempt's access even if the process stays alive to fetch a second page.

The following design and trials are **proposals** for [spec 19](19-adapters.md) and Q209. No service or adapter implements them yet.

## Mark one message as read

Work and Personal both have a message numbered 42. Someone marks the Work message as read while offline. Mail saves the flag and the pending edit in one transaction. The edit has a durable ID so Mail can recognize the same change after a restart. No adapter has to run for the flag to change on screen.

When Mail can reach the server, it asks the system to apply that edit. The system checks Mail's identity, the signed adapter deployment and interface version, and permission for this action on this source. It creates a fresh channel for this attempt. Knowing the edit ID grants no access.

| Participant | What it can use for this attempt |
| --- | --- |
| Mail | Its own Work source, pending edit, local sequence and last known server revision. Only Mail writes its acknowledgement. |
| System account service | The signed-in session, verified caller, account and source, current grant version, approved adapter, target, action, allowed fields, deadline and attempt ID. The service binds these to the channel. |
| Adapter worker | The message key within that source, desired read flag, revision if needed, and the channel for this one change. It can report a conflict, a new revision or a bounded failure. It receives no message body, sender, folder listing or Personal data. |

The worker maps the edit to the provider's supported operation and translates the permitted response into Mail's result. The system authenticates the exchange. It checks the allowed action, object and values before sending, limits the response to the expected fields and ties the acknowledgement to the actual exchange. A worker cannot choose an account, redirect a request or invent a successful write.

For reading a page of changes, bind the channel to one source, a cursor, a field list and a maximum page size. A second page needs a new attempt. For a calendar edit, the calendar service is the writer. A change to an occurrence needs its key, revision and changed fields. It grants no access to the address book.

## Where access stops

Settings can show authorized labels and connection status separately. The worker receives no account list, passwords, reusable tokens, cookies, other app data or database handles. Keep direct networking, persistent storage and unrelated local services outside the worker's sandbox. Keep credentials and message content out of diagnostics.

An authenticated mailbox socket could let a worker delete messages even if it never learns the password. A proxy that signs any request would have the same problem. Use a restricted operation that the system can enforce, or an equally narrow provider facility. A protocol that needs a trusted command parser or transport must wait for that support. This adds protocol work to the trusted service and limits which adapters can ship independently.

1. **Dispatch.** Check the live binding before every exchange. Reject a second use of a completed attempt. Capture which operations may already have reached the provider.
2. **Delivery.** Check the binding again before passing data to the worker and before delivering its result or error to the writer. Serialize delivery with revocation. Mail rechecks its source, pending edit and sequence in the transaction that accepts the reply. A newer local edit wins.
3. **End.** Close the attempt's channel on completion, failure, cancellation or deadline. A saved method or queued callback cannot restart it. On grant withdrawal, account removal, sign-out, crash or worker replacement, invalidate all affected channels and subscriptions first. Cancel outstanding work and retire the affected process. A restarted service starts with no live channels.
4. **Reconnect.** Require a new grant check and a fresh attempt even for the same sign-in. Verify continuity of the original account, source and server before resuming a pending edit. A new account called Work never inherits the queue. Leave Personal running.

If Work disconnects after the server changes the flag, a late reply is discarded. Mail keeps the edit pending. Under fresh authority, read the flag and revision before deciding whether to retry. For a send, look for a provider receipt or a matching operation ID first. If the result is still uncertain, show that state and avoid an automatic duplicate. Cancellation cannot recall a message already sent.

## What we took from the reference app

Keep the host in charge of storage. Separate display information from access, bind each request to a connection, reread current state when accepting a change and contain a failure to that connection. Give each call its own client that expires on return, including saved functions and callbacks. These patterns came from a source review.

For D260, put the checks in the system and keep authentication there too. Expiring a client only controls work that goes through it. Restrict other routes to the account and cut off access immediately, even if shutting down the worker takes longer. No reference code or provider data is needed for the trial.

## Background updates

**Open in Q547.** The owner raised mail, file and calendar updates as cases that may need a continuous connection. A quiet mailbox can still have a listener waiting for new mail. Which protocols need that listener? When does it count as idle? How does the person see and stop it under [D85](../decisions/D085-no-app-runs-in-the-background-unseen.md)? Work with OS and Kit on what happens during sleep, on battery and on metered networks.

**Proposal.** Authorize a subscription to changes in the Work mailbox separately from individual reads and writes. A notification that mail changed can prompt Mail to fetch a page through a fresh channel. Check the subscription before delivering each notice and again on reconnect. If Work access ends, close its subscription and discard queued notices. Personal continues. Sign-out ends both.

## First trial

Use generated accounts and a recording provider. Check what arrives at the worker, provider and writer separately. The transport, enforcement for each protocol and the shared calendar and contacts service remain open under Q209.

- Fetch ten Work pages in one process. Check for ten distinct channels and reject a call saved from the first page. Measure time to first result, total time and peak memory. Verify that Personal and a second app use separate processes.
- Leave a Work subscription waiting between updates. Revoke access while a notice is queued, then reconnect. Verify that the old notice never reaches Mail and that the new subscription needs fresh permission.
- Mark Work 42 as read. Try changing the key, setting another flag and reading Personal 42. The provider should see exactly one allowed change.
- Revoke before dispatch, after dispatch and while a result or error awaits delivery. Expect no send in the first case and no stale delivery in any case. Verify the pending edit survives restart.
- Reconnect with the same label and a different source. Try a saved method and an old reply. Neither should affect the new source. Reconcile an uncertain send once the original source returns.
- Fail the Work adapter or change its version. Personal should continue. Check that the next Work attempt needs a compatible deployment and a new channel.
