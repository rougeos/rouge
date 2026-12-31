# @rouge-kit/web

A web page in an app. It is laid out, clipped, faded and animated like any other element, with the app's own
elements above it.

A page is an object that lives apart from the view that shows it, so a tab keeps its history and forms while
the interface around it changes:

```tsx
const page = openWebPage({ address: "https://example.org/", onNewPage: (offer) => open(offer.accept()) });
const { title, canGoBack } = useWebState(page);
<WebView page={page} label={title} />
```

`useWebPage` is the same for one page of a screen, and `fakeWebPage(state)` one without an engine. For an
address alone there is `<WebView src="https://…"/>`.

`src` is the first address, not the present one. The page goes on by itself, and `onStateChange` tells where
it is: show that, and never give it back as `src`, or each step of the page is visited again. The app's own
visits are calls:

```tsx
<WebView ref={page} src={HOME} onStateChange={(state) => setAddress(state.url)} />
<Button onPress={() => page.current?.navigate(HELP)}>Help</Button>
```

Cookies and site data are kept in a profile: `profile(name)` is there again after a restart, and
`privateProfile()` is in memory only and gone with its last page. Without the prop a page is in
`profile("default")`. Two profiles share nothing.

```tsx
<WebView src={HOME} profile={profile("work")} />
```

For a page that may download, give `onDownload` to `openWebPage`, `useWebPage` or `offer.accept`.
Inside the handler, `download.save(path)` takes an absolute path chosen by the app. Without it the
download is refused. `download.cancel()` also stops a transfer in progress. `download.profile` and
`download.result` stay with the download when the tab closes. See [Downloads](../../docs/web-view.md#downloads).

The page is drawn by an engine in a program of its own on Linux, so a page that crashes or hangs takes
nothing of the app with it. The view then shows a notice with a Reload button over the last picture.

The props, the design and its limits are in [docs/web-view.md](../../docs/web-view.md). The whole design, of which a first part is built, is in [docs/proposals/web-view-component.md](../../docs/proposals/web-view-component.md).

The native module needs its `web` feature (`crates/node-host`).
