// A small browser built from plain framework elements: an address field, back, forward and
// reload, and the page below in a rounded, clipped panel. One of our popovers opens over the
// page, a second web view sits beside it, and a button animates the side view's size and
// opacity on a spring: web content is an element of our scene like any other.
import { useRef, useState } from "react";
import { WebView, type WebViewHandle, type WebViewState } from "@rouge-kit/react";

function Tool({ label, testID, disabled, onPress }: { label: string; testID: string; disabled?: boolean; onPress: () => void }) {
  return (
    <view testID={testID} role="button" aria-label={testID} focusable disabled={disabled} onPress={onPress} className="h-8 min-w-8 px-2 items-center justify-center rounded-lg hover:bg-raised active:bg-line disabled:opacity-40">
      <text className="text-base text-ink">{label}</text>
    </view>
  );
}

function normalise(s: string) {
  const t = s.trim();
  if (/^[a-z]+:/i.test(t)) return t;
  if (t.includes(".") && !t.includes(" ")) return `https://${t}`;
  return `https://duckduckgo.com/?q=${encodeURIComponent(t)}`;
}

export function App({ start, side }: { start: string; side: string }) {
  const page = useRef<WebViewHandle>(null);
  const [state, setState] = useState<WebViewState>({ url: start, title: "", loading: true, canGoBack: false, canGoForward: false });
  const [address, setAddress] = useState(start);
  const [editing, setEditing] = useState(false);
  const [popover, setPopover] = useState(false);
  const [small, setSmall] = useState(false);
  const [first, setFirst] = useState<number | null>(null);

  return (
    <view className="flex-row w-full h-full gap-3 p-3 bg-canvas">
      <view className="grow h-full gap-2">
        <view className="flex-row items-center gap-1 h-9">
          <Tool testID="back" label="‹" disabled={!state.canGoBack} onPress={() => page.current?.back()} />
          <Tool testID="forward" label="›" disabled={!state.canGoForward} onPress={() => page.current?.forward()} />
          <Tool testID="reload" label={state.loading ? "×" : "↻"} onPress={() => (state.loading ? page.current?.stop() : page.current?.reload())} />
          <input
            testID="address"
            className="grow h-8 px-3 rounded-lg bg-surface text-sm text-ink border border-line focus:border-accent"
            value={editing ? address : state.url}
            onFocus={() => (setEditing(true), setAddress(state.url))}
            onBlur={() => setEditing(false)}
            onChangeText={setAddress}
            onSubmit={(t) => (page.current?.navigate(normalise(t)), setEditing(false))}
          />
          <Tool testID="popover" label="☰" onPress={() => setPopover((p) => !p)} />
          <Tool testID="animate" label="⇔" onPress={() => setSmall((s) => !s)} />
        </view>
        <view className="flex-row items-center gap-2 h-4 px-1">
          <text className="text-xs text-muted truncate grow">{state.title || " "}</text>
          <text className="text-xs text-muted">{first == null ? "" : `first frame ${first.toFixed(0)} ms`}</text>
        </view>
        <view testID="panel" className="grow w-full rounded-2xl corner-continuous overflow-hidden border border-line bg-surface">
          <WebView ref={page} testID="page" src={start} className="w-full h-full" onStateChange={setState} onFirstFrame={setFirst} />
        </view>
        {popover && (
          <view testID="our-popover" className="absolute right-14 top-12 w-64 gap-2 p-4 rounded-xl corner-continuous bg-surface/90 backdrop-blur-lg border border-line shadow-xl enter-scale exit-scale">
            <text className="text-sm font-semibold text-ink">Our popover</text>
            <text className="text-xs text-muted">Drawn by the framework above the web page, blurred through.</text>
            <Tool testID="close-popover" label="Close" onPress={() => setPopover(false)} />
          </view>
        )}
      </view>
      <view
        testID="side"
        className="h-full rounded-2xl corner-continuous overflow-hidden border border-line bg-surface"
        spring={[0.6, 0.25]}
        style={{ w: small ? 220 : 420, opacity: small ? 0.45 : 1, scale: small ? 0.94 : 1 }}
      >
        <WebView testID="side-page" src={side} className="w-full h-full" />
      </view>
    </view>
  );
}
