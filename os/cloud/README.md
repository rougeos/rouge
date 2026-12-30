# os/cloud: our small services, on one Cloudflare Worker

[D565](../../decisions/D565-small-services-on-one-cloudflare-worker.md). One Worker, no storage, one route so far:

| Request | Answer |
| --- | --- |
| `GET` or `HEAD` of `/`, plain or HTTPS | `204 No Content`, `Cache-Control: no-store` |
| another path | 404 |
| another method | 405 |

It is what [rouge-online](../services/online/README.md) asks ([D453](../../decisions/D453-a-small-server-says-whether-a-computer-is-online.md)). Finding the place ([D467](../../decisions/D467-finding-where-the-computer-is.md)) can become a second line of `routes` in `src/worker.js`; it is not built.

**Not deployed.** No account and no name are chosen.

## Test

`npm ci && npm test`, with Node and `openssl`, in an OrbStack machine or on a runner. It runs the Worker in [workerd](https://github.com/cloudflare/workerd), Cloudflare's own runtime, on this computer alone. It does not show what Cloudflare's network does in front of a Worker.

## Deploying, once there is an account and a name

1. The name's zone is added to the account. Register the name where its name servers can be changed, so that it can leave again.
2. In `wrangler.jsonc`: `"routes": [{ "pattern": "THE.NAME", "custom_domain": true }]`.
3. `npx wrangler@VERSION deploy`, with a version pinned here at that time.
4. **The zone's settings.** Each of these would break the answer or keep more than we say:

| Setting | Must be | Why |
| --- | --- | --- |
| Always Use HTTPS | off | A redirected plain question reads as a sign-in page, on every computer. |
| HSTS | off | Nothing here needs it. |
| [Browser Integrity Check](https://developers.cloudflare.com/waf/tools/browser-integrity-check/) | off for the name (it is **on** by default) | It challenges a request with no User-Agent, and ours has none. |
| Bot Fight Mode, Under Attack mode, rate or challenge rules | off for the name | A challenge is no 204. |
| TLS 1.3 | on | rouge-online speaks nothing older. |
| Network Error Logging | off | It asks browsers to send reports. |
| Logs: Workers Logs, Logpush | off | Nothing about a single request is kept. |

5. Then, from outside: `curl -i http://THE.NAME/` and `curl -i --tlsv1.3 -A "" https://THE.NAME/` both give 204 and no `Location`.
6. The certificate's root is one that the [server file](../services/online/README.md#the-file-that-names-our-servers) lists.

## What it costs, and what is kept

- A computer asks once over HTTPS, and plain only when that is not answered soon. 100,000 computers that ask 30 times a day (assumed) are 3 million requests a day. The free plan stops at [100,000 a day](https://developers.cloudflare.com/workers/platform/limits/) and then answers with an error. The [paid plan](https://developers.cloudflare.com/workers/platform/pricing/) is about 30 US dollars a month at that load.
- Our side keeps no line. Cloudflare still counts requests for its dashboard, and sees each one's address and time. Its [privacy policy](https://www.cloudflare.com/privacypolicy/) gives no period for that. Whoever has the account can also watch requests live (`wrangler tail`).
