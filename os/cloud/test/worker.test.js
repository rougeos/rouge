// SPDX-License-Identifier: GPL-3.0-only
// The Worker in Cloudflare's own runtime, workerd, on this computer alone: no
// account, no internet. A root and a certificate are made on the spot with the
// `openssl` command. The requests are the bytes that rouge-online sends.

import assert from "node:assert/strict";
import { execFileSync, spawn } from "node:child_process";
import { copyFileSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from "node:fs";
import net from "node:net";
import { tmpdir } from "node:os";
import { join } from "node:path";
import { after, before, test } from "node:test";
import tls from "node:tls";

const here = join(import.meta.dirname, "..");
const folder = mkdtempSync(join(tmpdir(), "small-services-"));
const ports = {};
let server;

// The settings' date, so that what is tried is what would run.
const date = /"compatibility_date": "([0-9-]+)"/.exec(readFileSync(join(here, "wrangler.jsonc"), "utf8"))[1];

before(async () => {
  execFileSync(
    "openssl",
    ["req", "-x509", "-newkey", "ec", "-pkeyopt", "ec_paramgen_curve:P-256", "-nodes", "-days", "2",
      "-subj", "/CN=check.test", "-addext", "subjectAltName=DNS:check.test", "-keyout", "key.pem", "-out", "cert.pem"],
    { cwd: folder, stdio: "ignore" },
  );
  copyFileSync(join(here, "src/worker.js"), join(folder, "worker.js"));
  writeFileSync(join(folder, "config.capnp"), `
using Workerd = import "/workerd/workerd.capnp";
const config :Workerd.Config = (
  services = [(name = "main", worker = (modules = [(name = "worker.js", esModule = embed "worker.js")], compatibilityDate = "${date}"))],
  sockets = [
    (name = "plain", address = "127.0.0.1:0", http = (), service = "main"),
    (name = "https", address = "127.0.0.1:0", https = (tlsOptions = (keypair = (privateKey = embed "key.pem", certificateChain = embed "cert.pem"))), service = "main"),
  ],
);
`);
  server = spawn(join(here, "node_modules/.bin/workerd"), ["serve", "--control-fd=3", join(folder, "config.capnp")], {
    stdio: ["ignore", "pipe", "pipe", "pipe"],
  });
  let said = "";
  for (const stream of [server.stdout, server.stderr]) stream.on("data", (d) => (said += d));
  server.said = () => said;
  await new Promise((ok, no) => {
    let lines = "";
    server.stdio[3].on("data", (d) => {
      lines += d;
      for (const line of lines.split("\n").slice(0, -1)) {
        const { event, socket, port } = JSON.parse(line);
        if (event === "listen") ports[socket] = port;
      }
      lines = lines.slice(lines.lastIndexOf("\n") + 1);
      if (ports.plain && ports.https) ok();
    });
    server.on("exit", (code) => no(new Error(`workerd ended with ${code}: ${said}`)));
  });
});

after(() => {
  server?.kill();
  rmSync(folder, { recursive: true, force: true });
});

// The whole reply to these bytes, over a connection of its own.
function asks(way, text) {
  return new Promise((ok, no) => {
    const to = { host: "127.0.0.1", port: ports[way] };
    const socket =
      way === "plain"
        ? net.connect(to, () => socket.write(text))
        : tls.connect({ ...to, servername: "check.test", ca: readFileSync(join(folder, "cert.pem")), minVersion: "TLSv1.3" }, () => socket.write(text));
    let got = "";
    socket.on("data", (d) => (got += d));
    socket.on("end", () => ok(got));
    socket.on("error", no);
    socket.setTimeout(10_000, () => socket.destroy(new Error("no reply")));
  });
}

// What os/services/online sends (src/question.rs, `request`): no more.
const question = (path = "/", method = "GET") => `${method} ${path} HTTP/1.1\r\nHost: check.test\r\nConnection: close\r\n\r\n`;

for (const way of ["plain", "https"]) {
  test(`${way}: the one answer, and no redirect`, async () => {
    const reply = await asks(way, question());
    assert.match(reply, /^HTTP\/1\.1 204 No Content\r\n/);
    assert.match(reply, /\r\nCache-Control: no-store\r\n/i);
    assert.doesNotMatch(reply, /\r\n(Location|Set-Cookie):/i);
    assert.equal(reply.slice(reply.indexOf("\r\n\r\n") + 4), "");
  });

  test(`${way}: nothing else is there`, async () => {
    assert.match(await asks(way, question("/favicon.ico")), /^HTTP\/1\.1 404 /);
    assert.match(await asks(way, question("/", "POST")), /^HTTP\/1\.1 405 /);
  });
}

test("no request leaves a line", async () => {
  const before = server.said();
  await asks("plain", question());
  await asks("https", question("/?who=somebody"));
  assert.equal(server.said(), before);
  assert.doesNotMatch(readFileSync(join(here, "src/worker.js"), "utf8"), /console\./);
});

test("the settings keep no logs and no address of Cloudflare's own", () => {
  const settings = readFileSync(join(here, "wrangler.jsonc"), "utf8").replace(/^\s*\/\/.*$/gm, "");
  const { observability, logpush, workers_dev, preview_urls } = JSON.parse(settings);
  assert.deepEqual({ observability, logpush, workers_dev, preview_urls }, { observability: { enabled: false }, logpush: false, workers_dev: false, preview_urls: false });
});
