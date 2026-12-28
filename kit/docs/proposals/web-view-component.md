# The web view as a developer writes it (proposal, T1658)

2026-12-26. A paper design: nothing here is built beyond the first proof ([web-view.md](../web-view.md)). Part of T1656; the embedding is T1659, the way of a frame is T1660.

Marks used for claims: **[doc]** verified in public documentation (linked), **[code]** read from our code, **[inf]** my inference.

## The answer in ten lines

1. A web page is an **object** (`WebPage`), and `<WebView page={page}/>` shows it. So a tab keeps its page, history and forms while the interface around it changes.
2. An app reads one **state** snapshot (address, address on its way, title, progress, history, error, question). The framework orders it, so a late answer never replaces a newer one.
3. Whatever a page asks of the app is a **question in the state**, answered later or never. Closing the page cancels it.
4. Everything starts **refused**: new pages, downloads, permissions, the message channel, leaving the allowed sites.
5. The element draws the ordinary things itself (dialogs, menus, lists, file chooser). The browser turns that off and draws its own.
6. There is **no way to run a script in a page**, to read its cookies or passwords, or to pass a flag to the engine.
7. A **profile** is a folder of the app's own, or nothing at all on disk (private). Two apps share nothing.
8. Sign-in with an outside provider should **not** use a web view: it goes to the person's browser, and the app learns only the answer.
9. Nothing in the interface names the engine, so the engine can be replaced or updated by itself.
10. First version: what the browser's first window and a sign-in page need, on Linux and macOS, sandboxed.

## 1. The shape

It lives in a package of its own, `@rouge-kit/web` (today `WebView` is in `@rouge-kit/react` **[code]**). The packaging step then sees from the dependency that an app needs the engine, and the developer writes nothing else **[inf]**, to agree with T1662.

| Name | What it is |
| --- | --- |
| `openWebPage(options)` | Makes a page that lives until `close()`. For tabs. |
| `useWebPage(options)` | The same, closed when the component goes away; a changed `address` navigates. For one page in a screen. |
| `useWebState(page)` | The page's state, redrawn on change. `page.state` is the same for code that is not a component. |
| `<WebView page={page} label={…}/>` | Shows the page. Placed, clipped, rounded and animated like any element; T1660 finds no limit on that **[code, T1660]**. |
| `privateProfile()`, `profile(name)` | Where a page's cookies and storage are (section 3). |
| `fakeWebPage(state)` | A page with made-up state and a still picture, for the canvas and tests. No engine runs. |

```ts
interface WebState {
  readonly address: string;          // the document on screen: what an address bar shows
  readonly pending?: { readonly address: string; readonly isFromPerson: boolean };   // on its way
  readonly refused?: { readonly address: string; readonly isRedirect: boolean };     // kept out by `stays`
  readonly origin: string;
  readonly title: string;
  readonly icon?: DecodedImage;
  readonly progress?: number;        // 0 to 1; undefined when nothing is loading
  readonly back: readonly WebVisit[];    // nearest first
  readonly forward: readonly WebVisit[];
  readonly security: "secure" | "insecure" | "broken";
  readonly error?: WebError;         // the page itself failed; a failed picture or frame is not here
  readonly life: "live" | "asleep" | "crashed" | "closed";
  readonly question?: WebQuestion;   // the page is waiting for an answer
  readonly sound: "quiet" | "playing" | "muted";
  readonly zoom: number;
  readonly found?: { readonly at: number; readonly count: number };
  readonly pointedLink?: string;     // for a status line
  readonly themeColor?: string;
}
```

Commands are methods on the page: `go(address)`, `back(steps?)`, `forward(steps?)`, `reload()`, `stop()`, `find(text)`, `findNext(isBackward)`, `setZoom(factor)`, `setMuted(isMuted)`, `sleep()`, `close()`, `keep()` (a record of its history, to open it again after a restart, 2.5).

**The address bar** shows the committed address. It shows a pending one only when the person asked for it (`go`), or the tab is new and empty. Otherwise a link to a slow site would put that site's name over another's content. `isFromPerson` is true for what `go` asked, as it was asked (a redirect does not change it), and false for what the page started.

**Nobody gets stuck.** A page's dialog says which site is speaking and never looks like one of the app's own. It holds only the page: the tab or view can be left and closed while it is open. After the second in a row the person can silence the page's dialogs.

**Leaving the allowed sites.** With `stays`, a navigation or a redirect to an address outside the list is not loaded, and the address is in `state.refused`. During a sign-in this happens with a company's own login server: the app says so and offers the person's browser.

A page with no view is hidden: it keeps running and stops drawing. A page **asleep** has given up its process; showing it loads it again. Scroll position and history come back; what was typed in a form may not **[inf]**, so a browser does not put a page with unsent input to sleep.

## 2. Three users

### 2.1 A sign-in page in an app

**With an outside provider (Google and the like): no web view.** The standard for native apps says they MUST NOT use an embedded view to sign in, because the app around it can read every keystroke ([RFC 8252, 8.12](https://www.rfc-editor.org/rfc/rfc8252)) **[doc]**. Google has refused such views since 2021 ([Google](https://developers.googleblog.com/upcoming-security-changes-to-googles-oauth-20-authorization-endpoint-in-embedded-webviews/)) **[doc]**.

```ts
// useProviderSignIn.ts
export const useProviderSignIn = controller(function useProviderSignIn(accounts: AccountWriter): ProviderSignInController {
  const signIn = async () => {
    const press = takePress();
    const request = accounts.startSignIn();   // the address, with a one-time secret
    const answer = await signInWithBrowser(request.address, { returnsTo: request.returnsTo, press });
    if (answer.kind === "returned") {
      await accounts.finishSignIn(request, answer.address);
    }
  };
  return { signIn };
});
```

`signInWithBrowser` belongs to `@rouge-kit/apps`, beside `openSettings`. It is not built. It opens the person's browser and gives the app the one address the provider sends back. Apple's systems have the same shape ([ASWebAuthenticationSession](https://developer.apple.com/documentation/authenticationservices/aswebauthenticationsession)) **[doc]**.

**With a server that allows it (our own, or a self-hosted one): a web view.**

```ts
// useAccountSignIn.ts
export const useAccountSignIn = controller(function useAccountSignIn(accounts: AccountWriter, onDone: () => void): AccountSignInController {
  const [request] = useState(() => accounts.startSignIn());
  const [isFailed, setFailed] = useState(false);
  const openInBrowser = () => void signInWithBrowser(request.address, { returnsTo: request.returnsTo, press: takePress() })
    .then((answer) => (answer.kind === "returned" ? accounts.finishSignIn(request, answer.address).then(onDone) : undefined));
  const page = useWebPage({
    profile: privateProfile(),
    address: request.address,
    stays: [request.origin],          // nothing else loads in this view
    endsAt: request.returnsTo,        // this address is never loaded; the app is given it
    onEnd: (address) => void accounts.finishSignIn(request, address).then(onDone, () => setFailed(true)),
  });
  return { page, isFailed, openInBrowser };
});
```

```tsx
// accountSignIn.tsx
import type { FC } from "react";
import { Button, Column, Text } from "@rouge-kit/components";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { useWebState, WebView } from "@rouge-kit/web";
import { useAccountSignIn } from "./useAccountSignIn.ts";

//
// Props.
//

interface AccountSignInProps {
  readonly accounts: AccountWriter;
  readonly onDone: () => void;
}

//
// Style.
//

const Layout = tiwi(Column)`
  grow
  gap-2
  p-3
`;

const Origin = tiwi(Text)`
  text-secondary
`;

const Page = tiwi(Column)`
  grow
  overflow-hidden
  rounded-lg
`;

//
// Component.
//

export const AccountSignIn: FC<AccountSignInProps> = props => {
  const { accounts, onDone } = props;
  const { page, isFailed, openInBrowser } = useAccountSignIn(accounts, onDone);
  const { origin, refused } = useWebState(page);

  return (
    <Layout>
      <Origin>{origin}</Origin>
      {isFailed ? <Text><Tr>Sign-in did not finish.</Tr></Text> : null}
      {refused ? <Button onPress={openInBrowser}><Tr>Continue in Browser</Tr></Button> : null}
      <Page>
        <WebView page={page} label={t`Sign In`} />
      </Page>
    </Layout>
  );
};
```

The app is given one address and nothing else: there is no call for the page's text, cookies or input. This is the honest limit: the view runs for the app, so a hostile app could still capture what is typed **[inf]**. Only the browser's process is a real wall, which is why outside providers go there.

### 2.2 A help page of our own files

```tsx
// help.tsx
import type { FC } from "react";
import { Column } from "@rouge-kit/components";
import { t } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { appFiles, privateProfile, useWebPage, WebView } from "@rouge-kit/web";

//
// Constants.
//

const HELP = appFiles("help");   // the app's own folder, served as an origin of its own, never file://

//
// Props.
//

interface HelpProps {
  readonly topic: string;
}

//
// Style.
//

const Layout = tiwi(Column)`
  grow
`;

//
// Component.
//

export const Help: FC<HelpProps> = props => {
  const { topic } = props;
  const page = useWebPage({
    profile: privateProfile(),
    address: HELP.address(`${topic}.html`),
    stays: [HELP.origin],
    outside: "browser",     // a pressed link elsewhere opens in the person's browser
    scripts: "off",
  });

  return (
    <Layout>
      <WebView page={page} label={t`Help`} />
    </Layout>
  );
};
```

It has no controller: it reads and writes nothing outside the view. `outside: "browser"` needs a way to open a web link, which the framework does not have today (`openFile` takes paths only) **[code]**.

### 2.3 One tab of a browser

The tabs live in the app's own store, not in the tree, so that side tabs and top tabs draw the same pages.

```ts
// useTabs.ts (part)
// Every tab has handlers of its own, also one that a page opened.
const handlersOf = (tab: TabId): WebPageHandlers => ({
  onNewPage: offer => {
    const opened = tabs.reserve({ openedBy: tab, profile: offer.profile });
    tabs.show(opened, offer.accept(handlersOf(opened)));
  },
  onDownload: downloads.start,             // download.save(), .cancel(), .state
  onVisit: visit => history.add(tab, visit),   // every document committed, none merged away
  onClosed: () => tabs.remove(tab),        // by itself or by close(), once
});
const openAddress = (address: string) => {
  const tab = tabs.reserve({ profile: profiles.current });
  tabs.show(tab, openWebPage({ profile: profiles.current, address, ...handlersOf(tab) }));
};
```

**A page that another page opens** (`window.open`, a link for a new tab) comes to `onNewPage` as an offer, not as a page. (Apps asked for it, T2086: handlers that are set when a page is made come too late for one that exists already.)

- `offer.accept(handlers)` gives the page. Its handlers are there before anything of it is told: the first visit, a download, and a page that it opens itself, which is offered to its own `onNewPage`.
- `offer.decline()`, or a handler that returns without having accepted, closes the page. So does having no `onNewPage`. An offer is answered once; a later `accept` or `decline` is an error in development and does nothing in a release.
- `offer.profile` is the opener's profile, and the page has it for its life. `accept` takes no other. What the person has selected meanwhile plays no part.
- The opener may be closed before the offer is handled: the offer stands, and the page goes on without its opener, as on the web.
- `offer.address` says what is opened, and `offer.isFromPress` whether a press asked for it. A browser declines the ones that no press asked for (pop-ups) and says so.
- Until it is answered the page is held by the framework: it may load, nothing it does is lost, and nothing of it is shown.
- What was held is told after the handler has returned, in the order it happened: visits, downloads, and offers of pages that it opened. So a tab is in the app's store before anything arrives for it.
- **The page closed itself before it was accepted.** (A page often opens another one only to start a download.) `accept` works as always. What was held is told, then `onClosed`, once, and the tab goes the way it goes for any page that closes itself. `page.state` is the state as it is now, for code that is not a component: its `life` is `closed` already when `accept` returns, so an app can leave such a tab out of sight.
- The page is let go of when it is closed, whoever closed it. `close()` on a closed one does nothing, so nobody has to know who was first.

```tsx
// browserTab.tsx
import { useState, type FC } from "react";
import { useCommandHandler } from "@rouge-kit/commands";
import { Button, Column, IconButton, Row, SearchField, Text, TextInput, Toolbar } from "@rouge-kit/components";
import { arrowLeft, arrowRight, rotateCw, x } from "@rouge-kit/icons";
import { t, Tr } from "@rouge-kit/intl";
import { tiwi } from "@rouge-kit/style";
import { useWebState, WebView, type WebPage } from "@rouge-kit/web";
import { CloseTab, Find, NewTab, OpenAddress, ZoomIn, ZoomOut } from "./commands.ts";
import { HistoryMenu } from "./historyMenu.tsx";
import { PageQuestion } from "./pageQuestion.tsx";

//
// Constants.
//

// Keys a page never gets in this browser, beside the system's own.
const RESERVED = [NewTab, CloseTab, OpenAddress];

//
// Props.
//

interface BrowserTabProps {
  readonly page: WebPage;
}

//
// Style.
//

const Layout = tiwi(Column)`
  grow
`;

const Progress = tiwi.view`
  h-0.5
  bg-accent
`;

const Page = tiwi(Column)`
  grow
`;

const Failure = tiwi(Column)`
  grow
  items-center
  justify-center
  gap-2
`;

//
// Component.
//

export const BrowserTab: FC<BrowserTabProps> = props => {
  const { page } = props;
  const state = useWebState(page);
  const [typed, setTyped] = useState<string | undefined>(undefined);
  const [isFinding, setFinding] = useState(false);
  useCommandHandler(Find, () => setFinding(true));
  useCommandHandler(ZoomIn, () => page.setZoom(state.zoom * 1.1));
  useCommandHandler(ZoomOut, () => page.setZoom(state.zoom / 1.1));

  return (
    <Layout>
      <Toolbar>
        <HistoryMenu visits={state.back} onPick={(steps) => page.back(steps)}>
          <IconButton icon={arrowLeft} label={t`Back`} isDisabled={state.back.length === 0} onPress={() => page.back()} />
        </HistoryMenu>
        <HistoryMenu visits={state.forward} onPick={(steps) => page.forward(steps)}>
          <IconButton icon={arrowRight} label={t`Forward`} isDisabled={state.forward.length === 0} onPress={() => page.forward()} />
        </HistoryMenu>
        {state.progress === undefined
          ? <IconButton icon={rotateCw} label={t`Reload`} onPress={() => page.reload()} />
          : <IconButton icon={x} label={t`Stop`} onPress={() => page.stop()} />}
        <TextInput
          label={t`Address`}
          value={typed ?? (state.pending && (state.pending.isFromPerson || state.address === "") ? state.pending.address : state.address)}
          onChange={setTyped}
          onCancel={() => setTyped(undefined)}
          onSubmit={(address) => { setTyped(undefined); page.go(address); }}
        />
      </Toolbar>
      {state.progress === undefined ? null : <Progress style={{ w: `${state.progress * 100}%` }} />}
      {isFinding ? (
        <Row>
          <SearchField onChange={(text) => page.find(text)} onSubmit={() => page.findNext(false)} />
          {state.found ? <Text><Tr>{state.found.at} of {state.found.count}</Tr></Text> : null}
        </Row>
      ) : null}
      {state.question ? <PageQuestion key={state.question.number} question={state.question} /> : null}
      {state.life === "crashed" || state.error ? (
        <Failure>
          <Text>{state.error ? <Tr>The page did not load.</Tr> : <Tr>The page stopped working.</Tr>}</Text>
          <Button onPress={() => page.reload()}><Tr>Reload</Tr></Button>
        </Failure>
      ) : (
        <Page>
          <WebView page={page} label={state.title} reservedCommands={RESERVED} hasOwnQuestions />
        </Page>
      )}
    </Layout>
  );
};
```

- **Title and icon** are in the same state; the tab list draws them.
- **A permission question** is `state.question` with `kind: "permission"`, the site's origin, and `answer("allow" | "refuse")`. `PageQuestion` draws it beside the address. Which answers are remembered is the browser's to keep.
- **A sleeping tab** needs no code here: showing it wakes it.
- **A hidden tab** keeps its question until someone looks. A tab asking is marked in the list.

### 2.4 A question, and how it ends (T2184)

Asked for by Apps, 2026-12-27. **Today no question reaches an app:** every one is refused in the engine, and `<WebView>` tells nothing of it. What exists is the numbers on the line between the framework and the engine ([web-view.md](../web-view.md#the-line)). The rest of this section is a proposal.

```ts
interface WebState {                              // added to section 1
  readonly document: number;                      // another number for each document committed, also at the same address
  readonly question?: WebQuestion;                // the one that has waited longest
  readonly questionsWaiting: number;              // with that one; at most 8 a page, the engine's side refuses the ninth
}
interface WebQuestion {                           // what is the same for every kind
  readonly number: number;                        // never used twice while the app runs, by no page
  readonly document: number;
  readonly origin: string;
  answer(answer: …): Promise<"counted" | "tooLate">;
}
// a handler of the page, beside onVisit
onQuestionEnded: (question: number, how: "answered" | "withdrawn" | "newDocument" | "closed" | "engineGone") => void;
```

**A question is one asking, not its words.** The same site asking for the same thing again is another question with another number. So an identical replacement is told apart by its number, never by its text.

| What happens | `document` | The question | `onQuestionEnded` |
| --- | --- | --- | --- |
| The page takes it back | the same | goes; the next that waits takes its place | `withdrawn` |
| The page takes it back and asks the same again | the same | another number | `withdrawn`, for the old one |
| A reload, or a link to the same address, is committed | another | goes, with all that wait | `newDocument`, for each |
| A load is on its way (`pending`) | the same | stays: the document on screen still asks it | |
| That load is stopped, or fails before it is committed | the same | stays. Read `state.question`: the page may have changed its mind meanwhile | |
| The page changes its own address (a step inside one document) | the same | stays | |
| The page or its tab is closed | | goes | `closed`, before `onClosed` |
| The engine ends | the same | goes | `engineGone` |

- **State is one picture.** There is no moment at which a new document's address stands beside the old one's question.
- **`answer` says whether it counted.** `counted`: the engine took it while the page was still asking. `tooLate`: it changed nothing; the question had ended, or was answered already. So a second press is `tooLate` too, and so is one that was on its way as the tab closed. An app remembers an answer ("always allow") when it reads `counted`, not at the press.
- **A tab that is opened again** from a saved address is another page. Its questions have other numbers, and nothing of the old tab's can answer them.

**A press that began on the old question.** Give the element the question's number as its key:

```tsx
{state.question ? <PageQuestion key={state.question.number} question={state.question} /> : null}
```

Without the key React keeps the button and gives it the new question's handler, so a press that goes down on the old one and up on the new one answers the new one. With it the old button goes, and its press with it. The dialogs that `<WebView>` draws itself do the same.

**A hidden page** goes on, and may ask. Its question waits, with no end of its own, until somebody looks or the page takes it back. It is in `page.state` like any other, so a list of tabs can mark it, also for a profile that is not on the screen. Going back to the page tells nothing by itself: draw what `state.question` says then. A swipe that is taken back answers nothing, as it calls nothing.

**Which one is shown.** The one that has waited longest, and one at a time. A dialog that holds the page is behind an earlier permission, not over it: a page could otherwise cover a question it asked with another.

**What needs a trial in the engine:**

- That each kind says when it was taken back. The embedded framework's public headers (read 2026-12-28) tell it for its general permission prompt, and for a page's dialogs all at once. For the camera and the microphone they have no such call, so today only a new document or a closing could end that question.
- Whether a hidden page's dialog waits, or the engine answers it by itself.
- The time between the page taking a question back and `state` saying so. A press in that time has to read `tooLate`.
- The key above, with real input: a press that goes down on the old button, the question replaced, and the release on the new one (a check of ours, no engine needed). A press names the element it went down on, so it should reach nobody; that is read in the code, not tried.

**Open, for the look of it:** whether a button of a question takes a press in its first half second. A page chooses the moment it asks, and could put the button under a press that is already on its way.

### 2.5 A page that is kept, and opened again (T2228, D501)

Asked for by Apps, 2026-12-27. **Nothing of this exists.** A `<WebView>` that is taken away takes its page along, with its history and what was typed (seen by Apps in the real engine). That a page lives without its view is the first version's (section 8); the record is the second's.

```ts
interface WebVisit { readonly number: number; readonly address: string; readonly title: string }   // one entry of the page's history: an address opened twice is two, going Back is the first one again
interface WebRecord {                             // plain data: an app writes it to its database as it is
  readonly profile: string;                       // the profile's own id, made with its folder: not its name
  readonly address: string;                       // of the visit it was taken at, readable without the engine
  readonly title: string;
  readonly history: string;                       // the engine's, opaque; may be too old one day
}
page.keep(): Promise<{ kind: "kept"; visit: number; record: WebRecord } | { kind: "nothing"; why: "closed" | "engineGone" | "private" | "noVisit" }>;
openWebPage({ profile, record, ...handlers });    // `record` or `address`, never both
recordFits(record, profile): "whole" | "addressOnly" | "otherProfile";
```

**What a record holds:** the visit on the screen, what is behind and before it with the place among them, and how far each was scrolled. It is taken at a committed visit, and `visit` says which, so an app knows what it has.

- **A load on its way is not in it.** After a restart the committed visit is back and the other is not asked for again. An app that wants to offer it saves `state.pending.address` itself, where `isFromPerson` is true.
- **A visit that sent a form** is shown again without sending it. Where the site cannot do that, the page asks first (a question, 2.4).
- **A private page gives none.**

**Saving it.** Ask after each `onVisit`, Back and Forward included. Which save is newer is the app's to count, one count a tab, taken before the ask:

```ts
const save = async (tab: Tab): Promise<void> => {
  const turn = ++tab.saves;                       // starts from the row's `saved` when the tab comes back
  const kept = await tab.page.keep();
  if (kept.kind === "kept") {
    db.run("UPDATE tabs SET record = ?, saved = ? WHERE id = ? AND saved < ?", [kept.record, turn, tab.id, turn]);
  }
};
```

- **A visit's number does not say it.** A, then B, then Back is at A again, with A's number: the save of B may arrive last, and must not win. Two saves of A, with a scroll between them, have one number too. The numbers hold while the page lives; a page that is opened from a record has new ones.
- **After a restart** the tab keeps its row, its `id` and its count, and goes on from there. A tab that was closed and is opened anew is another row, with another `id`.
- A record that arrives after Close finds no row and changes nothing. One that a later one has overtaken changes nothing either. When the engine has gone, the record written before still holds.

**Opening it.**

- The page is there at once with the record's address, title and history, and **asleep**: nothing is loaded before it is shown. Fifty tabs cost one page.
- Shown, it loads its visit once. That commit is told by `onVisit` with `isReopened: true`, so a browser does not write it into its history a second time. Nobody calls `go` for it.
- Back and Forward then lead where they led, each loading when it is reached.

| `recordFits` | What it means | What opening does |
| --- | --- | --- |
| `whole` | | as above |
| `addressOnly` | the engine cannot read the history any more | opens the address in its own profile, with nothing behind or before; `state.isHistoryLost` is true, so that the browser can say it |
| `otherProfile` | the profile is gone, or this is another one; one made anew under the same name is another | nothing: no page is made, no address asked for. It is an error to try |

**What needs a trial, and what stands in the way today.** The embedded framework lets an app read a page's visits, and has no call to give them back (its public headers, read 2026-12-28). So until the engine is our own embedding, every record would be `addressOnly`. The trial then has to show: that a history comes back in the same profile after the app has ended, also when it was killed; that a stopped or pending load is not in it; that one address visited twice gives two visits; what a newer engine says of an older record; and what of a form's text is in it. That last one is to be decided before it is built: the record lies in the app's own data.

## 3. Everything a page can ask

"Proof" is the first proof on macOS **[code]**. Who: **E** engine, **F** framework, **A** app. "1" is needed in the first version; "2" before people use the browser daily; "3" later.

| Asked | Proof | Who | The developer sees | Version |
| --- | --- | --- | --- | --- |
| Go, back, forward, reload, stop | yes | E, F | page methods, `state` | 1 |
| Refuse a navigation; leave the allowed sites | no | F | `stays`, `outside`, `endsAt`; a list the framework checks, not a callback | 1 |
| Links to other programs (`mailto:`) | no | F, A | a question; an ordinary app opens them on a press | 2 |
| New window or tab | loads in the same view | E, A | `onNewPage(offer)`: `accept(handlers)` or `decline()`; it keeps its opener and its opener's profile; no handler closes it (2.3) | 1 |
| Alert, confirm, prompt, "leave this page?" | no | E, F | drawn by the element, or `state.question`; names the site; never holds the person; can be silenced after the second | 1 |
| Choose a file, a folder | no | F | the system's file dialog (D239); nothing to write | 1 (one file), 2 |
| Download | no | E, A | `onDownload`; no handler refuses it, and the page's person is told | 2 (refuse with a notice in 1) |
| Camera, microphone, place, notifications, clipboard reading, screen | refused | E, F, A | a question that names the site, for our browser from its first release (D255); in any other app refused, until that is designed | 2 (refused in 1) |
| Certificate failure | load error | E, F | `state.error`; only the browser may offer to go on | 1 (the error) |
| Name and password of a server or proxy; client certificate | no | E, F | drawn by the element, or a question | 2 |
| Context menu | no | E lists, F draws | our menu; an app may add its commands | 1 (copy, paste, back), 2 |
| Select list, date picker | yes, drawn by the engine | E, F | nothing; later our own list from the engine's entries | 1 |
| Tooltips | no | F | nothing | 1 |
| Cursors | yes | E, F | nothing | 1 |
| Drag and drop, both ways | no | E, F | nothing; a drop of files gives the page only those files | 2 |
| Full screen | no | E, F, A | `state`; the browser hides its interface; Escape always leaves | 2 |
| Printing | no | E, F | `page.print()`, our print dialog | 3 |
| Spelling | no | E | the person's setting | 2 |
| Input methods, emoji picker, dictation | forwarded, not tried | F, system | nothing; on our system it waits for the compositor's text input (T616) | 1 |
| Copy, cut, paste, undo, select all from menus | keys only | F | the standard commands act on a focused page | 1 |
| Keyboard shortcuts | page takes all | E, F | Quit, close window, switch window and the system's keys never reach a page, in any app; more are reserved by `reservedCommands`; an unused key comes back to the app's commands | 1 |
| Media keys, what is playing | no | E, F | `state.sound`, `setMuted`; the system's media interface is the app's declaration (D408) | 2 |
| Find in page | no | E | `find`, `state.found` | 2 |
| Zoom | no | E | `setZoom`, pinch | 2 |
| Dark mode, reduced motion, language | no | F | follows the system; `colorScheme` to force it | 1 |
| Accent, selection color, scroll bars | engine's own | E, F | follow the system's; nothing to write | 2 |
| Focus and Tab in and out | Tab never leaves | E, F | part of our Tab order; Tab leaving is a notice from the engine, not a question | 1 |
| Accessibility tree | no | E gives, F exposes | nothing | 2; blocks a release |
| Page's title bar color | no | E | `state.themeColor` | 3 |
| User agent | engine's own | F | not settable by ordinary apps; per page for the browser | 1 |
| Saved passwords, passkeys | no | E, A | none in an app's view; the browser's own | 2 (browser) |
| Picture in picture | no | E, F | a window of ours | 3 |
| Page crashed, page hung | no | E, F | `state.life`, a hung question | 1 (crashed) |
| Inspector | no | E | `page.inspect()`; development builds and the browser | 2 |
| Extensions | no | E | `@rouge-kit/web/browser`, not for ordinary apps | 3 |
| Protected media | no | E | set aside (the owner) | later |

**Keys no page ever gets.** Quit, closing the window, switching windows and the system's own keys are kept from the page by the framework, in every app, with nothing for the developer to write. `reservedCommands` adds to them, for an app such as the browser.

Where the three "cannot be asked" cases come from **[code, T1659: read in the engine's public headers]**: a new window is made inside one call, keys are routed in one call, and Tab leaving is a notice. All the others can be answered later.

## 4. Profiles

A profile is one person's web identity: cookies, site storage, cache, site permissions and saved sign-ins.

| Question | Proposal |
| --- | --- |
| Who owns the folder | The app. It is inside the app's own data, so removing the app removes it, and backup follows the app's folder. |
| What two apps share | The engine's files only. Never a cookie, a password or a process (T1659 recommends one engine process per app, inside the app's sandbox). |
| Default for a web view | `profile("default")` of that app. Sign-in and help examples use a private one. |
| Private | In memory only, gone when its last page closes. What the person saved as a download stays. Swap and the graphics driver's caches are outside what we can promise **[inf]**. |
| The browser needs more | Many named profiles side by side in one window; list and delete them; clear by kind and time; site permissions listed and revoked; import; extensions per profile. |
| What lives outside a profile | The browser's history, bookmarks, open tabs and sync: its own database, ours to design. |

A page's profile is fixed when it is made; a page opened by another has its opener's. Passwords and passkeys belong to the system's keychain once it exists (Q180).

## 5. How an app and a page talk

Off unless asked for. For an app's own pages; the browser's first window uses none.

```ts
const player = webChannel({
  origins: [HELP.origin],
  fromPage: { seek: shape<{ seconds: number }>() },
  toPage: { position: shape<{ seconds: number }>() },
});
const page = useWebPage({ profile: privateProfile(), address, channel: player, onMessage: (name, value) => … });
page.send(player, "position", { seconds: 12 });
```

In the page: `kit.send("seek", { seconds: 4 })` and `kit.on("position", …)`.

**The rules.** Messages are named, typed plain data, checked against the shape on arrival, with a size limit. Only the top document, only on a named origin, and the origin is read with each message. The channel stops when the document changes.

**What must be impossible:**

- A page calling anything the app did not declare, or a frame inside the page using the channel.
- An origin written as `*`, or a plain `http` origin from the network.
- The app running a script in a page. The proof's `eval` leaves the public interface.
- An object of the app's appearing in the page, or a call that makes the page wait.
- The app reading a page's cookies, passwords or form values, or another app's profile.
- An app turning off the sandbox or certificate checks, or handing the engine a flag. Pages run sandboxed from the first version.

The reasons are other systems' history: Android's first bridge put an object in every frame with no way to know who called ([Android](https://developer.android.com/privacy-and-security/risks/insecure-webview-native-bridges)) **[doc]**, and Microsoft asks developers to avoid generic proxies and to check the origin each time ([WebView2](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/security)) **[doc]**.

## 6. Other systems

| System | What a developer writes | Got right | Regrets in public |
| --- | --- | --- | --- |
| Apple, WebKit | `WKWebView` with delegates; since the 2025 releases a `WebPage` model beside `WebView` | State apart from the view ([WebPage](https://developer.apple.com/documentation/webkit/webpage)); private and named data stores ([WebKit](https://webkit.org/blog/14423/building-profiles-with-new-webkit-api/)); a new window keeps its configuration ([delegate](https://developer.apple.com/documentation/webkit/wkuidelegate/webview(_:createwebviewwith:for:windowfeatures:))) | The old in-process view, `UIWebView`, deprecated in 2018's release ([doc](https://developer.apple.com/documentation/uikit/uiwebview)) |
| Microsoft, WebView2 | A control with events; web messages | Switches to turn off messages, objects, scripts, dialogs; crash events with advice ([events](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/process-related-events)); questions that can be answered later ([new window](https://learn.microsoft.com/en-us/dotnet/api/microsoft.web.webview2.core.corewebview2newwindowrequestedeventargs)) | Those switches start on; the default data folder sits beside the program and can fail ([folders](https://learn.microsoft.com/en-us/microsoft-edge/webview2/concepts/user-data-folder)) |
| Android WebView | A view with a client object | Origin-listed message listener ([WebViewCompat](https://developer.android.com/reference/androidx/webkit/WebViewCompat)); app files served as a web origin ([loader](https://developer.android.com/reference/androidx/webkit/WebViewAssetLoader)) | The object bridge ([risk](https://developer.android.com/privacy-and-security/risks/insecure-webview-native-bridges)); `file://` access settings deprecated ([risk](https://developer.android.com/privacy-and-security/risks/webview-unsafe-file-inclusion)); an unhandled renderer crash takes the app down ([client](https://developer.android.com/reference/android/webkit/WebViewClient)) |
| The embedded framework (CEF) | C++ handlers | A handler for each question; off screen, downloads and permissions are refused by default | Off screen it cannot have extensions (T1656's desk study) |
| Electron | A second window-like view and a preload script | A small named bridge; sender checks | The `<webview>` tag is advised against ([tag](https://www.electronjs.org/docs/latest/api/webview-tag)); `BrowserView` deprecated ([blog](https://www.electronjs.org/blog/migrate-to-webcontentsview)); permissions are approved by default ([checklist](https://www.electronjs.org/docs/latest/tutorial/security)) |

All links read 2026-12-26. "Got right" and "Regrets" are my reading of those pages **[inf]**; deprecations and defaults are **[doc]**.

Taken from them: page apart from view; questions answered later; refusal by default; files as an origin; a message channel with named origins; a crash never takes the app down.

## 7. In Rust

The same names, in the form of spec 13, section 5 (D64). Only `tiwi!` exists of the Rust interface today, so this is a proposal on a proposal.

```rust
// Help.
tiwi! {
    Layout = view "flex flex-col grow" {}
}

pub struct HelpProps {
    pub topic: String,
}

pub fn help(props: HelpProps) -> Element {
    let files = app_files("help");
    let page = use_web_page(
        PageOptions::new(files.address(&format!("{}.html", props.topic)))
            .profile(Profile::private())
            .stays([files.origin()])
            .outside(Outside::Browser)
            .scripts(Scripts::Off),
    );
    Layout::new().child(web_view(&page).label(t("Help")))
}

// Sign-in in a web view: the controller, then the component.
pub fn use_account_sign_in(accounts: Accounts, on_done: Callback) -> AccountSignIn {
    let request = use_state(|| accounts.start_sign_in());
    let page = use_web_page(
        PageOptions::new(request.address())
            .profile(Profile::private())
            .stays([request.origin()])
            .ends_at(request.returns_to(), move |address| accounts.finish_sign_in(request.get(), address, on_done)),
    );
    AccountSignIn { page }
}

// A browser's tab: the part that differs from the above.
let page = open_web_page(
    PageOptions::new(address)
        .profile(Profile::named("default"))
        .on_new_page(open_tab)
        .on_download(start_download),
);
let state = use_web_state(&page);
match &state.question {
    Some(Question::Permission(ask)) => permission_bar(ask),
    Some(other) => page_question(other),
    None => Element::empty(),
}
web_view(&page).reserved_commands(RESERVED).has_own_questions(true)
```

`WebState` is a struct and `Question` an enum, so a Rust app cannot forget a kind of question.

## 8. Order

**Before anything:** a page drawn on Linux (T1660), the engine sandboxed, and the engine as its own package (T1662). The line between the framework and the engine carries this interface in its own words, with a number (T1659).

**First version: the browser's first window and a sign-in page.**

- `WebPage`, `<WebView>`, the state with address and pending address apart, ordering of late answers.
- Go, follow, back and forward with their lists, reload, stop, title, icon, progress, error, crash.
- A page kept alive with no view, across side and top tabs.
- The default and private profiles; `stays` and `endsAt`; `onNewPage`.
- The proof's `eval` leaves the public interface.
- Dialogs, one-file chooser, a small context menu, Tab in and out, reserved shortcuts, editing commands, input methods, dark mode.
- Downloads and permissions refused, visibly.
- `fakeWebPage` for the canvas.

The sign-in needs no more than this. The outside-provider sign-in (`signInWithBrowser`) is a separate, small piece of `@rouge-kit/apps`.

**Second: a browser to use every day.** Accessibility, downloads, permissions, find, zoom, drag and drop, full screen, passwords, many profiles, sleeping tabs, restoring after restart, media, the inspector, app files and `outside: "browser"`, the message channel.

Nothing of ours is released with a web view before accessibility is in.

**Later:** extensions, printing, picture in picture, protected media.

**Two things the browser and the Store need that are not the component's:** the running engine's version and "a newer one waits for a restart" (noted in T503), and a picture of a page as an image, for tab previews and the restore picture. The proof keeps the last frame but cannot copy it out **[code, T1660]**.

## For the owner

**Answered on 2026-12-27 ([D255](../../../decisions/D255-web-pages-inside-apps.md)):** yes to 1, 2 and 4. On 3, our browser has all of it from its first release; for other apps it is designed later.

1. **Sign-in with outside providers goes to the person's browser, not a view inside the app.** Recommended: yes. It is the standard and Google requires it. Cost: the person leaves the app for a moment, a browser must be installed (another one until ours ships), and we build the way back.
2. **May every app open a web link in the person's browser, only on a press by them?** Recommended: yes, as apps may open a page of Settings (D234). Cost: an app can put data into the address it opens, and the person sees it only as the page loads.
3. **May a web view inside an ordinary app ever use the camera, microphone, place, notifications or the screen?** Recommended: not in the first version; later only what the app itself was given, with a question naming the site. Cost: a video call page inside an app does not work until then.
4. **Do web views inside apps fill saved passwords and passkeys?** Recommended: no, only the browser. Cost: a person types a password by hand in an app's own sign-in; question 1 spares them that for outside providers.
