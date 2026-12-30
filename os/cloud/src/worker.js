// SPDX-License-Identifier: GPL-3.0-only
// Our small services (D565, os/cloud/README.md). One so far: "am I online?"
// (D453), asked by os/services/online. It logs nothing and keeps nothing.

// The one answer, plain and over HTTPS alike. Never a redirect: a plain
// question that is sent elsewhere reads as a hotel's sign-in page.
function online() {
  return new Response(null, { status: 204, headers: { "Cache-Control": "no-store" } });
}

// By the request's path. A second service is a second line here.
const routes = new Map([["/", online]]);

export default {
  fetch(request) {
    const route = routes.get(new URL(request.url).pathname);
    if (!route) return new Response(null, { status: 404 });
    if (request.method !== "GET" && request.method !== "HEAD") {
      return new Response(null, { status: 405, headers: { Allow: "GET, HEAD" } });
    }
    return route(request);
  },
};
