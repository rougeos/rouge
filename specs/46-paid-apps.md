# 46. Paid apps and purchases inside apps

**Status: a proposal (task T3078), read by the apps', the desktop's and Flatport's coordinators. Nothing is built, and the owner has not decided on it.** What follows from decisions is in section 5. Fees and business matters are not in this text.

An app on Rouge can charge a person without asking them for their card details ([D153](../decisions/D153-payment-services-for-apps.md)). The person approves the purchase in a window that the system draws. The app never sees the card. Free apps stay as they are, with no account.

Names used here: the **purchase service** is a new service on the computer. **Our store server** is the web service that keeps who bought what. A **payment company** holds the cards and moves the money. A **signed note** is a short document that says what a person may use. It is checked without a network.

Interface names, paths and field names below are proposals. How our store server works inside is not described.

## 1. What people see

### A person

- **Buys.** A page says "Free to download. The full version is $5." The person installs, tries, and presses Buy. The system's password question appears, with the app, its maker, the product, the price and the seller's name beside the field. They type their password, and the app unlocks. The first time, they make a store account in Software, and give a card on the payment company's page in the browser.
- **Approves again.** Their bank may ask for its own confirmation, on a page in the browser. The system cannot skip it.
- **Subscribes** (later). The window says the price, how often it is charged, when first, and how to stop.
- **Ends a subscription.** In Software, on a Purchases page, or on a web page. It runs to the end of what was paid. Removing an app does not end it, so the system says so and offers to.
- **Asks for a refund** on the same page. The page shows: asked, being looked at, refunded, or refused with the reason.
- **Moves to a new computer.** They sign in to the store account and press Restore. Nothing is charged again. Files do not come back this way.
- **After a refund or an ended subscription** the paid part stops. The app stays installed. The person's data is not removed or locked by the system. Developers must keep it readable; that is a term of the store, and the system cannot force it inside an app.
- **Offline.** What was bought once keeps working on that computer. A subscription works to the end of the paid time plus 14 days. Buying needs the network.
- **Nobody is charged twice because an answer was lost.** The person sees "Checking your purchase", and Buy for that product is held until the answer is known, also after a restart. If that takes days, our store server settles it with the payment company. Meanwhile the Purchases page shows it, and everything else works, other purchases included.

### A developer

- Registers, and is confirmed as the publisher. Only a confirmed publisher can sell.
- Lists products: a one-time unlock, later a paid download, a subscription, a consumable (something used up, such as coins).
- Tries everything with pretend money, on their own computer, before anything is public.
- Gets notices on their server, may ask what a buyer owns, and can check a signed note with our public keys.
- Gets a buyer code that differs for each developer. No name and no email address.

An app in our store may charge in its own way instead (assumed, section 5).

## 2. The pieces on the computer

```
 app (sandboxed) --portal--> purchase service ----HTTPS----> our store server ----> payment company
                               |     ^                              |
 account service <-- asks -----+     |                              +---> developer's server
  (password question, buying key)    |
 Software ----local interface--------+
 apps service --- tokens -----------+
```

| Piece | What it does |
| --- | --- |
| Purchase service | New, one for each signed-in person, apart from the [apps service](../os/docs/apps-service.md): it holds the reading key and talks to the store, the other installs code. It cannot buy by itself. It starts only when asked |
| Account service | Puts the password question, and holds the buying key (proposed) |
| Portal | What a sandboxed app may ask (section 3a) |
| Software | Shows prices and the Purchases page, and is where the store account is made |
| Apps service | Installs. For a paid download it gets the tokens and hands them to its download step |

| What | Where it is kept |
| --- | --- |
| Card and bank details | Only at the payment company |
| The record of purchases, refunds and subscriptions (the truth) | Our store server |
| The reading key, the signed notes, unanswered requests | The person's encrypted folder |
| The buying key | With the account service, out of reach of the person's programs (proposed) |
| The public keys that check notes | The OS image, and published (section 3d) |

### The password question and the two keys

The system already has a password question over the desktop, and one of its kinds is an app asking whether it is really you ([D475](../decisions/D475-apps-may-ask-whether-it-is-you.md), task T2530). It is on `main`, switched on in the test image only. The account service puts it, the compositor reads the keys, the program of the locked screen draws it, and no other program learns what is typed, or how much.

A purchase is proposed as **one more kind of that question**. App, maker, product, price and seller stand in the same card as the password field. There are never two windows. Nothing of this kind is built.

- It holds no web page. A card or a bank's confirmation opens in the person's browser.
- It shows only an **offer** that our store server signed: app, source, maker, product, price, period and seller. The account service checks that signature with the keys in the OS image, so nobody on the computer can put another name or price on the card (proposed).
- The names of the app, the maker and the product are somebody else's text: cut at a length limit, shown in quotes, never made part of our sentences.
- The app passes the activation token of the person's press. With none, or when the app is not in front, the question waits without the keyboard until the person presses it. The call is not refused.
- It ends when the screen locks or the computer sleeps. With no password given the purchase is `cancelled`; after the password the request goes on.
- One such question stands at a time on the whole computer, and refusals in a row bring a wait, as for today's questions.
- It is read aloud and used by keyboard alone as the other questions are.

**Two keys (proposed; this changes the account service).**

| Key | Held by | What it allows |
| --- | --- | --- |
| Reading key | The purchase service, in the person's folder | Lists, Restore, download tokens, ending a subscription, asking for a refund |
| Buying key | The account service | Signs one purchase, after a right password only |

The signature covers the offer that the card showed, with the request, the computer and the time. Our store server takes a purchase only with it. So a program of the person's that is not sandboxed can read what was bought, end a subscription or ask for a refund. It cannot buy, as long as the buying key that our store server knows is the account service's (next paragraph). The card and the charge cannot differ. The server also sets limits, for example asking for the store sign-in again for a large sum.

**How the buying key gets known (proposed, not worked out).** It has a code of its own, in an email that says what it allows: "this computer may buy". The code is typed into the system's own question, never into Software, and the account service signs it with the new key. The purchase service only carries that on. The same way serves a new computer, a changed password and a large sum. **Limit:** a program that can read the person's email can read this code too.

**Limit.** A full-screen app can paint a look-alike and collect a typed password. A fake cannot charge anything through the system.

### Several people, a child, an organization

- Each person on a computer has their own store account and purchases, as apps are already installed per person ([D34](open-questions.md)). One person's purchase does not unlock for another.
- A child's account (assumed for the first version): it cannot buy. The system shows a message with Close and no password field: "Ask an administrator of this computer". A later version lets an administrator approve and pay. This follows "nothing new without a yes" ([D460](../decisions/D460-families-what-comes-first.md)).
- On an organization's computers purchases are off until the organization's rules turn them on (proposed).

## 3. The API

### Things used everywhere

| Name | Form |
| --- | --- |
| `app` | the Flatpak app id, `com.example.Draw` |
| `product` | chosen by the developer, unique in the app: `a-z 0-9 . _ -`, at most 64 |
| `kind` | `unlock`, `download`, `subscription`, `consumable` |
| `price` | `{"amount": 500, "currency": "USD"}`, the amount in the currency's smallest unit |
| `period` | how often a subscription charges, `P1M`, `P1Y` |
| `source` | the name, in the image's list of sources, of the source the app was installed from (proposed) |
| `request` | a UUID made by whoever starts something, kept until its end is known |
| `transaction` | made by our store server, opaque text |
| `buyer` | opaque text, the same for one person across one developer's apps |
| time | RFC 3339, UTC |

**An app is its id and its source.** Another source's build of the same id, or one from a file, gets nothing of it: no notes, no buyer code, and `not_sold_here` on buying.

**Text.** Our store server gives amounts, currencies, periods and the makers' own names. The computer makes every sentence and price text, in the person's language.

A reader ignores fields it does not know. It treats a state or code it does not know as `unknown`, never as failed or done.

### a. App to system

A D-Bus interface on the session bus, `com.rougeos.portal.Purchases`, at `/com/rougeos/portal/purchases`. It has a `version` property, now 1. Calls that may show a window return a request object and answer with a `Response` signal, as desktop portals do.

The app's id and source are taken from its sandbox and its installation by the service, never from a message. A sandboxed app cannot reach a name of ours unless it is allowed to, so its package declares `--talk-name=com.rougeos.portal.Purchases`. Proposed: this is granted with no question, since the interface shows an app only its own things. What every app may have is the owner's to decide, one permission at a time, so this needs their yes.

| Call | In | Out |
| --- | --- | --- |
| `GetProducts` | `products as` (empty: all) | `aa{sv}`: `product s`, `kind s`, `name s`, `description s`, `amount x`, `currency s`, `period s`; and `as_of t` |
| `Purchase` | `parent_window s`, `product s`, `request s`, `options a{sv}` (`activation_token s`) | Response: `request s`, `state s`, `reason s`, `transaction s`, `note s` |
| `GetPurchase` | `request s` | the same fields, now |
| `Continue` | `request s`, `options a{sv}` | while `waiting`: opens the bank's or card page again. Response: as `Purchase` |
| `GiveUp` | `request s` | Response: `not_possible` with `given_up` once our store server says that nothing was or will be charged, else the state as it is |
| `GetUnfinished` | | `aa{sv}`: this app's purchases that are `waiting` or `unknown` |
| `GetEntitlements` | | `completeness s`, `why s`, `number t`, `entitlements aa{sv}`: `product`, `kind`, `until`, `transaction`, `note` |
| `Restore` | `parent_window s` | Response: as `GetEntitlements`, after asking the store |
| `MarkDelivered` | `transaction s` | nothing. For consumables |
| `Manage` | `parent_window s` | opens the Purchases page at this app |
| `GetKeys` | | the public keys, for an app that checks notes itself |
| signal `Changed` | `number t` | something was bought, renewed, ended or refunded: ask again |

**Offline,** `GetProducts` answers the last products it knew, with their date. With none it fails with `Offline`.

**What is owned.** `completeness` is `whole` or `not_known`, and `why` then says `not_signed_in`, `records_unreadable`, `never_fetched` or `stale` (a note is past its time and could not be renewed). **An app must not take away what was paid for because of `not_known`:** a product missing from such a list is not "not bought". `until` is the time in the note (`exp`): the end of the paid time plus the 14 days. An entry whose `until` has passed has ended. `number` only rises. An app that was closed, or missed a signal, sees by it that it is behind.

| `state` | Meaning | The app |
| --- | --- | --- |
| `completed` | Bought. `note` is there | unlocks |
| `cancelled` | Closed before the approval. Nothing was sent | does nothing |
| `waiting` | Someone has to act, or the payment is still in progress. `reason`: `bank`, `card`, `payment`, `administrator` | says so, and waits for `Changed` |
| `not_possible` | Nothing was charged. `reason`: `offline`, `not_signed_in`, `child`, `organization`, `declined`, `expired` (the approval or the bank's page ran out), `given_up`, `not_sold_here` | says why |
| `unknown` | It is not known whether money moved | says "checking", and asks `GetPurchase` later. Never starts another |
| `refunded` | Only from `GetPurchase`: bought, then refunded | treats it as not bought |

Once the password was given, closing anything (the bank's page included) does not make it `cancelled`: it is `waiting` or `unknown` until the server says.

Errors (the call was refused, nothing happened), under `com.rougeos.portal.Error.`: `NotAvailable`, `Offline`, `UnknownProduct`, `AlreadyOwned` (call `GetEntitlements`), `Busy` (a password question stands, perhaps another app's), `UnknownRequest`, `BadRequest`. `UnknownRequest` says that the service never got that request, so starting again is safe. It is given only when the service has read its own records whole.

**A lost answer.** The service writes `request` to disk before the question appears. The same `request` again returns the same purchase and never a second one. An app that lost its `request` (a crash) finds it with `GetUnfinished`; a new `Purchase` of the same product meanwhile answers with the old one, and the old `request` says so. Money taken and the app not told: the note is there at the next start.

**Consumables.** `MarkDelivered` is safe to repeat. Without a network the service keeps the mark and sends it later. One that is not marked within 3 days is refunded (proposed). The 3 days count only from when our store server knows that the computer has the note, and nothing is refunded until that computer has been in touch again after them, sending its kept marks first.

Example:

```
Purchase("", "pro", "6f1c0d3e-2a55-4b8e-9d0a-1c7e5b9a4f21", {"activation_token": "..."})
Response 0: {"request": "6f1c0d3e-...", "state": "completed", "reason": "",
             "transaction": "tx_8Qd2", "note": "eyJhbGciOiJFZERTQSIs..."}
```

**For apps on our framework (the kit)** this is a package: products, what is owned as live data, buy, restore. It trusts the portal's plain fields and does not check notes itself. `cancelled` and `waiting` stay words of their own, beside the four outcomes our apps use for services (done, failed, not sent, unknown: [D237](../decisions/D237-apps-call-our-services-through-one-client.md)). The client of D237 speaks to Varlink services, so the portal needs its own piece in the kit. A stand-in with pretend money, which runs without the service, lets apps be developed on other systems.

**For Software.** A local Varlink interface, `com.rougeos.Purchases` (proposed). Who may call it follows the apps service's rule of today: the image names Software's id, and a sandboxed app gets nothing. A program of the person's outside a sandbox counts as the person.

| Call | In | Out |
| --- | --- | --- |
| `Products` | `app`, `source` | products and prices, `as_of`; also before the app is installed |
| `Buy` | `app`, `source`, `product`, `request`, activation token | the states of the table above |
| `Continue`, `GiveUp` | `request` | as in the portal |
| `Unfinished` | | requests still `waiting` or `unknown`, also after a restart, so that Software keeps none itself |
| `Purchases` | | every purchase, with the app's name, maker and icon in the list itself (an app may have left the store), and refunds with their state |
| `Subscriptions` | `app`, `source` | `yes` with the list, `no`, or `not_known`; answered from the computer, for the question before an app is removed |
| `End` | `subscription` | the day it ends |
| `Refund` | `request`, `transaction`, `reason` | its state |
| `Account` | | signed in or not, or `not_known` |
| `SignIn`, `Confirm` | the email address, then the code | makes or opens the account, and registers the computer for reading. Buying is allowed in the system's question (section 2) |
| `Restore` | | as for apps, for all of them |
| `Watch` | | the whole state at each change, with marks, as the apps service does |

**On another Linux system** the portal is missing. The app gets "no such name" and uses its own means, or shows nothing to buy.

### b. Computer to our store server

HTTPS and JSON, under `/v1/`.

**How a computer proves itself.** At sign-in it makes the reading key, an Ed25519 pair, and sends the public half. Afterwards each request carries `Store-Device`, `Store-Time` and `Store-Signature`: a signature over method, path with query, time and the SHA-256 of the body. The server refuses a time too far from its own (`clock_wrong`, with its time). A person can see their computers and remove one.

A purchase carries a second header, `Store-Approval`: the buying key's signature over what the card showed (section 2). What was signed is in the body: the offer as our store server made it, and the time. The server takes an approval for a new request only for a few minutes, so that an old one cannot charge later.

| Call | Proof | Sends | Gets |
| --- | --- | --- | --- |
| `GET /v1/catalog/apps/{app}?source=&country=` | none | | `seller_name`, `developer_name`, products: names, description, price, period, and for each its signed `offer` with the time until which it holds |
| `POST /v1/sign-in` | none | `email` | `sign_in` (id). A code goes to the address |
| `POST /v1/sign-in/{id}` | the code | `code`, `device_key`, `device_name` | `device`, `country` |
| `POST /v1/buying-keys` | device | | `id`. A code of its own goes to the address |
| `PUT /v1/buying-keys/{id}` | device | `approval_key`, `signature`: that key's over `id` and the code | `{}` |
| `GET /v1/devices`, `DELETE /v1/devices/{device}` | device | | the computers |
| `PUT /v1/purchases/{request}` | device and approval | `offer` (as signed by the server), `approved` (the time) | a purchase |
| `PUT /v1/purchases/{request}/giving-up` | device | | the purchase: `not_possible` with `given_up` once the payment is closed, else as it is |
| `GET /v1/purchases/{request}` | device | | a purchase |
| `GET /v1/entitlements?app=&source=` | device | | `notes`. This is Restore and refresh |
| `PUT /v1/receipts/{transaction}` | device | | `{}`: the computer has the note |
| `PUT /v1/deliveries/{transaction}` | device | | `{}` |
| `GET /v1/transactions`, `GET /v1/subscriptions` | device | | lists for the Purchases page |
| `PUT /v1/subscriptions/{id}/ending` | device | | the subscription, with `ends` |
| `PUT /v1/refunds/{request}`, `GET` the same | device | `transaction`, `reason` | `state`: `asked`, `looked_at`, `refunded`, `refused` with `why` |
| `POST /v1/download-tokens` | device | `refs` | `tokens`: `token`, `refs`, `expires` |
| `GET /v1/keys` | none | | public keys (section 3d) |

The account here is the smallest that works (an email address and a code). It is assumed to be one account for all our later services; its design is its own work.

A purchase:

```
PUT /v1/purchases/6f1c0d3e-2a55-4b8e-9d0a-1c7e5b9a4f21
Store-Approval: <signature of the buying key>
{"offer": "eyJhbGciOiJFZERTQSIs...", "approved": "2027-03-02T10:14:10Z"}

200
{"state": "waiting", "reason": "bank",
 "open": "https://pay.example/s/k3J9", "transaction": "tx_8Qd2", "note": null}
```

`offer` holds the app, its source, the product, the names, the price and the seller, as the card showed them. `open` is a page of the payment company, for a card or a bank's confirmation. The purchase service opens it in the person's browser; no app sees it. The purchase is `waiting` meanwhile, and the computer asks until the server says how it ended. `state` and `reason` are those of section 3a.

Opening a page that shows a price asks the catalog. Our store server learns by that which app's page was opened, the country and the network address, with no account and no computer named. Lists ask nothing: the source's catalogue says only free, paid, or has things to buy (proposed).

**Idempotence.** Every call that changes what someone bought or pays is a `PUT` on an id the computer made or already knows. The same call again gives the first result. The same id with another body is refused (`id_reused`). A refusal before any money could move (`price_changed`, `approval_too_old`, `bad_request`) does not use the id up: the computer shows the new price, and the person approves again. So after a lost answer the computer asks again, as often as it likes. `unknown_id` after a lost answer does not yet mean "not charged", since the first call can still be on its way. It is sure once the approval is too old to be taken.

**Errors:**

```
409
{"error": {"code": "price_changed", "message": "The price is now different.",
           "price": {"amount": 2500, "currency": "USD"}}}
```

| Status | Codes |
| --- | --- |
| 400 | `bad_request` |
| 401 | `not_signed_in`, `device_removed`, `clock_wrong` |
| 403 | `not_allowed` |
| 404 | `unknown_app`, `unknown_product`, `unknown_id` |
| 409 | `price_changed`, `approval_too_old`, `already_owned`, `id_reused` |
| 429 | `slow_down`, with `retry_after` in seconds |
| 5xx | `server`, with `retry_after`. For a `PUT`, the outcome is unknown until a `GET` says |

**Versions.** New fields and new calls keep `/v1`. A change that an old computer would read wrongly is `/v2`, and `/v1` is then kept for computers that have not updated. For how long is open.

### c. Our store server and a developer's server

**Notices.** We `POST` to an address the developer gives:

```
{"id": "nt_51Ac", "sequence": 118, "type": "refund.completed",
 "created": "2027-03-02T10:15:00Z", "test": false,
 "app": "com.example.Draw", "product": "pro",
 "buyer": "by_7Hq0", "transaction": "tx_8Qd2"}
```

- Types: `purchase.completed`, `refund.completed`, `subscription.renewed`, `subscription.ending`, `subscription.ended`, `payment.failed`.
- Signed with one of our keys, over the body, in a `Store-Signature` header that names the key.
- Repeated, with longer pauses, until answered with a 2xx status. The developer's server must accept the same `id` twice.
- `sequence` rises for one developer. Notices can arrive out of order.

**A question it may ask**, with a secret key of the developer:

```
GET /v1/developer/apps/com.example.Draw/buyers/by_7Hq0
Authorization: Bearer <developer key>

200 {"entitlements": [{"product": "pro", "kind": "unlock", "transaction": "tx_8Qd2", "expires": null}]}
```

### d. The signed note

A JSON Web Signature in its compact form (RFC 7515), signed with Ed25519 (RFC 8037), so any language has a library for it.

```
header  {"alg": "EdDSA", "kid": "2027-a", "typ": "rouge-note+jwt"}
claims  {"v": 1, "iss": "https://store.example",
         "app": "com.example.Draw", "source": "flatport", "product": "pro", "kind": "unlock",
         "buyer": "by_7Hq0", "transaction": "tx_8Qd2",
         "device": "<thumbprint of the computer's key>",
         "iat": 1803981300, "refresh_after": 1804586100, "test": false}
```

`exp` is present for subscriptions only: the end of the paid time plus 14 days. A one-time purchase has none.

**To check it:** `alg` is `EdDSA`, and anything else is refused; the signature with the key `kid` names; `iss`; `app` and `source`; `exp` if present. Notes for pretend money are signed with keys of their own, which are listed apart and which a released app does not accept; `test` says the same in words. Whether a purchase is a test is our store server's decision, for an account that the developer named as a tester, and not the computer's. The purchase service also checks `device` (the reading key), and remembers the latest time it has seen, so that turning the clock back does not extend a subscription for long.

**Public keys** are at `GET /v1/keys`, as a JSON Web Key Set (RFC 7517), and in the OS image. A developer's server takes them from the address, an app from `GetKeys`. New keys are published before they sign.

**What a note does not do.**

- It is no sign-in. A developer's server cannot tell from a note alone that the sender is the computer it was made for.
- A server that holds a note does not learn of a refund from it. It learns from the notices, or asks.
- It is no copy protection. A computer that never connects again keeps a one-time purchase, and a determined person can patch an app on their own computer.

### Paid downloads

Flatpak has its own mechanism for this. Read in Flatpak's source:

- A build can carry a token type (`xa.token-type`); the source's signed summary lists it per ref (key `tokt`). Only builds with a type other than 0 need a token.
- A `.flatpakrepo` file can name an authenticator (`AuthenticatorName`). It is a D-Bus service on the session bus with the interface `org.freedesktop.Flatpak.Authenticator`.
- Flatpak calls `RequestRefTokens` with the refs, their commits and types. The answer is `tokens`: each a text with the refs it is for. An empty text means none is needed. A flag says that no window may be shown.
- Flatpak sends the token as `Authorization: Bearer` on the download.

A download never shows a window: the purchase happens first. An update of a paid app therefore renews silently.

Limits: this gates downloading and nothing more. It does not stop a buyer from passing a copy on. It knows nothing of subscriptions or purchases inside an app. A paid app can also be a free download with a one-time unlock, which needs none of this.

**Look and Install in the apps service.** `can` gets one more word, `NeedsPurchase`, with the product. It is the last in the order, after the reasons why this computer would refuse the app anyway (`NoRuntime`, and the planned `NeedsDevMode`): nobody should be sold an app that then does not install. `Install` refuses with the same word. Looking needs no token: the permissions, sizes and runtime that `Look` shows are in the source's summary, which is not gated (read in the code of both; not tried with a marked build). The library's public calls do not say there whether a build is marked, so the apps service learns "paid" from the catalogue or the purchase service.

**The download step (proposed, to be tried).** The download step reaches no local service today, and Flatpak asks the authenticator from the process that downloads. So the apps service gets the tokens from the purchase service first, for the refs and commits it is about to fetch, and starts the step with a private bus socket. A small authenticator of ours answers there with just those tokens. Flatpak is used as it is, and the process that reads strangers' data can ask for nothing else. To be tried:

- whether the library takes that bus from its environment;
- the step's unit allows no local sockets at all today, so it has to allow one kind without reaching the other services;
- a retry, and a long download during which a token runs out.

The computer uses only the authenticator that the OS image names for a source, whatever the source says, and never installs one.

**Updates.** An app that cannot be updated because it is not bought any more, or nobody is signed in to the store, gets a named error of its own (`NotBought`, `NotSignedIn`). It stops no other app's update, and is not tried again at every round.

## 4. What Flatport's service has to learn

Flatport is a source of apps in our image. Its service will probably move to a repository of its own; that is not decided. In this order, and with free apps unchanged at every step:

1. **Mark paid builds.** The build of a paid download carries a token type, and the summary lists it. Other builds carry none, and neither do the parts that Flatpak fetches beside an app, such as its languages (`ID.Locale`): only the app's own ref is gated.
2. **Check a token before gated files.** For a marked build, the commit object and the static delta superblock are served only with a good token for that app, else status 401, and are not kept by shared caches. Flat-manager, the server software Flathub uses, gates these two. All other files, the summary and the refs among them, are served as today. These two are addressed by a build's hash and not by the app, so publishing also writes a list of the gated hashes with the ref of each.
3. **Trust the store's tokens.** Our store server signs the tokens; Flatport needs only the public key to check them. A token names whole refs (`app/com.example.Draw/x86_64/stable`), never the beginning of one, and expires soon.
4. **Name the authenticator** in Flatport's `.flatpakrepo`, with `AuthenticatorInstall=false`. The copy of that file in the OS image changes with it. Flatpak asks an authenticator only for a build with a token type, so free apps install as before on every Linux system.
5. **Renewal for updates** works without the person: short tokens, fetched as needed. The service keeps no session.
6. **Decide what happens to earlier free builds** when an app becomes paid. Proposed: they stay downloadable until old builds are cleared away as usual. A developer who needs it sooner has their hashes put on the list of step 2.
7. **Say in the source's catalogue** whether an app is free, paid, or has things to buy (proposed).

## 5. Decided, assumed, open

### Decided

- Apps can charge without asking for payment details ([D153](../decisions/D153-payment-services-for-apps.md)).
- The technical part of this design is public; the money part is not (owner, 2027-01-02).
- How the web service works inside is not part of this text; the API is (owner, 2027-01-02).

### Assumed, while the owner has not answered

| Question | Assumed here | If answered otherwise |
| --- | --- | --- |
| Whose name is on the receipt | The server gives it as `seller_name` | No change to the calls. Refund and support handling may move |
| What a purchase belongs to | One online account for all our later services | A store-only account: the same calls. No account, a code per purchase: sign-in, devices and Restore are redone |
| Must apps in our store use it | No; the store page says how each app charges | If paid apps or all digital purchases must: store rules and review change, not the calls |
| What is built first | Pretend money; then free download with a one-time unlock; then paid downloads; then subscriptions | Paid downloads first: section 4 and the download step move to the front |
| Also on other Linux systems | Ours only at first. Keys and note form are public, so it stays possible | If yes: the portal and the service are published for others, and the window there is not ours to control |

### Open

- How the buying key gets known to our store server, in detail (section 2): first time, a new computer, a changed password.
- Whether the download step can be given its private bus (to be tried).
- Whether the `flatpak` command, outside the apps service, can fetch a paid app (proposed: not at first).
- The account: lost address, deletion, how it joins other services ([Q148](open-questions.md), [Q501](open-questions.md)).
- Countries, currencies, price tables.
- The refund rule.
- Review of paid apps, and what happens to buyers when an app leaves the store.
- Apps that stay without updates after a refund: whether security repairs still come (proposed: yes).
- A self-hosted server ([D150](../decisions/D150-self-hosted-server.md)): proposed, nothing with money.
- How long `/v1` is kept.
