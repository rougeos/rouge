// Whether a page has a use for a sideways stroke of the wheel (docs/web-view.md, "A sideways stroke"). It runs
// in a world of its own in every frame: the page can neither call it nor change what it calls by changing the
// built-ins that it sees. The engine calls it with `null` to listen, and with a point to look from the top
// frame at what is above a frame of another site.
(function (point) {
  "use strict";
  // Scroll places are fractions, sizes whole numbers: less than this is no room.
  const SLACK = 1;

  const style = element => element.ownerDocument.defaultView.getComputedStyle(element);

  // Whether the content begins at the right, so that `scrollLeft` goes from -max to 0.
  function startsAtRight(css) {
    if (css.writingMode === "vertical-rl" || css.writingMode === "sideways-rl") return true;
    const isRtl = css.writingMode === "horizontal-tb" && css.direction === "rtl";
    const isReversed = css.display.includes("flex") && css.flexDirection === "row-reverse";
    return isRtl !== isReversed;
  }

  // Whether `element` can still scroll the way of `dx`, the wheel's `deltaX`.
  function hasRoom(element, css, dx) {
    const max = element.scrollWidth - element.clientWidth;
    if (max < SLACK) return false;
    const low = startsAtRight(css) ? -max : 0;
    return dx < 0 ? element.scrollLeft > low + SLACK : element.scrollLeft < low + max - SLACK;
  }

  // An element and all that holds it, out of the shadow trees that it is in.
  function upFrom(element) {
    const path = [];
    for (let node = element; node; node = node.assignedSlot || node.parentNode || node.host) path.push(node);
    return path;
  }

  // Whether a document has a use for it, from the elements of `path` out to its viewport.
  function isKept(path, document, dx) {
    const root = document.documentElement;
    if (!root) return false;
    const rootStyle = style(root);
    // While the root says nothing, what the body says of its overflow is the viewport's.
    const isFromBody = !!document.body && rootStyle.overflowX === "visible" && rootStyle.overflowY === "visible";
    for (const element of path) {
      if (element.nodeType !== 1 || element === root || element === document.scrollingElement || (isFromBody && element === document.body)) continue;
      const css = style(element);
      const overflow = css.overflowX;
      // A field's text scrolls too, whatever its overflow says.
      if ((overflow === "auto" || overflow === "scroll" || element.localName === "input") && hasRoom(element, css, dx)) return true;
      if (overflow !== "visible" && overflow !== "clip" && css.overscrollBehaviorX !== "auto") return true;
    }
    const viewport = isFromBody ? style(document.body) : rootStyle;
    const written = document.body ? style(document.body) : rootStyle;
    if (viewport.overflowX !== "hidden" && viewport.overflowX !== "clip" && hasRoom(document.scrollingElement || root, written, dx)) return true;
    return rootStyle.overscrollBehaviorX !== "auto";
  }

  // What a pinch has made wider than the window pans by itself.
  function isPanned(dx) {
    const seen = window.visualViewport;
    if (!seen || seen.scale <= 1.01) return false;
    return dx < 0 ? seen.offsetLeft > SLACK : seen.offsetLeft + seen.width < document.documentElement.clientWidth - SLACK;
  }

  // For the frames of its own site it walks on itself. `above`: how far below the top the frame is past whose
  // edge it cannot look.
  function look(path, dx) {
    let frame = window;
    while (true) {
      if (isKept(path, frame.document, dx)) return { found: "kept" };
      if (frame === frame.parent) return { found: isPanned(dx) ? "kept" : "free" };
      const element = frame.frameElement;
      if (!element) {
        let depth = 0;
        for (let w = frame; w !== w.parent; w = w.parent) depth++;
        return { found: "above", depth };
      }
      path = upFrom(element);
      frame = element.ownerDocument.defaultView;
    }
  }

  if (point) {
    const [x, y, dx] = point;
    const seen = window.visualViewport;
    const at = [seen.offsetLeft + x / seen.scale, seen.offsetTop + y / seen.scale];
    let hit = document.elementFromPoint(...at);
    while (hit && hit.shadowRoot) {
      const within = hit.shadowRoot.elementFromPoint(...at);
      if (!within || within === hit) break;
      hit = within;
    }
    // Something else is there by now: the page's.
    if (!hit || !["iframe", "frame", "object", "embed"].includes(hit.localName)) return "kept";
    return isKept(upFrom(hit), document, dx) || isPanned(dx) ? "kept" : "free";
  }

  // Added before the page's own scripts, so it hears each wheel first. Not passive: the engine then asks here
  // before it scrolls, at the first movement of a stroke, so what is read is from before.
  window.addEventListener("wheel", event => {
    const { deltaX: dx, deltaY: dy } = event;
    if (!event.isTrusted || !(Math.abs(dx) > Math.abs(dy))) return;
    const said = look(event.composedPath(), dx);
    // Once all have heard it: a page that handles the wheel itself has said so by then.
    setTimeout(() => window.kitStroke(JSON.stringify({ ...said, found: event.defaultPrevented ? "kept" : said.found, dx, dy })), 0);
  }, { capture: true, passive: false });
})
