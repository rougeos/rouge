# @rouge-kit/web

A web page as an element of an app: `<WebView src="https://…"/>`. It is laid out, clipped, faded and
animated like any other element, with the app's own elements above it.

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

The page is drawn by an engine in a program of its own on Linux, so a page that crashes or hangs takes
nothing of the app with it. The view then shows a notice with a Reload button over the last picture.

The props, the design and its limits are in [docs/web-view.md](../../docs/web-view.md). What a developer
will write is proposed in [docs/proposals/web-view-component.md](../../docs/proposals/web-view-component.md).

The native module needs its `web` feature (`crates/node-host`).
