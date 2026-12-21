// The Node test's script (task T231; integrity test N1): an ES module that
// uses what the desktop's shell and apps use at run time, and prints one
// key=value line per check. Run by rouge-test-node as an unprivileged user.
import { createRequire } from 'node:module';
import { DatabaseSync } from 'node:sqlite';
import { Worker } from 'node:worker_threads';
import net from 'node:net';
import crypto from 'node:crypto';
import zlib from 'node:zlib';
import fs from 'node:fs';
import os from 'node:os';
import path from 'node:path';
import { execFileSync } from 'node:child_process';

const out = (k, v) => console.log(`${k}=${v}`);
const tmp = fs.mkdtempSync(path.join(os.tmpdir(), 'rouge-node-'));

out('version', process.version);
out('napi', process.versions.napi);
out('modules_abi', process.versions.modules);
out('versions', JSON.stringify(process.versions));
// Which libraries are the image's (node_shared_*) and which ICU (icu_*).
const v = process.config.variables;
out('config', JSON.stringify(Object.fromEntries(Object.entries(v)
  .filter(([k]) => k.startsWith('node_shared') || k.startsWith('icu_') || k === 'v8_enable_i18n_support'
    || k === 'v8_enable_pointer_compression' || k === 'node_use_openssl' || k === 'v8_enable_temporal_support'))));
out('esm', 'ok');
out('temporal', typeof globalThis.Temporal);

// SQLite through node:sqlite.
const db = new DatabaseSync(path.join(tmp, 'a.db'));
db.exec('CREATE TABLE t (k TEXT, v INTEGER)');
db.prepare('INSERT INTO t VALUES (?, ?)').run('a', 41);
out('sqlite', db.prepare('SELECT v + 1 AS v FROM t').get().v === 42 ? 'ok' : 'bad');
out('sqlite_version', db.prepare('SELECT sqlite_version() AS v').get().v);
db.close();

// crypto (OpenSSL).
const h = crypto.createHash('sha256').update('rouge').digest('hex');
out('crypto', h === crypto.hash('sha256', 'rouge') && crypto.randomBytes(16).length === 16 ? 'ok' : 'bad');
out('openssl_version', process.versions.openssl);

// zlib, brotli, zstd.
const data = Buffer.from('rouge '.repeat(1000));
const z = zlib.inflateSync(zlib.deflateSync(data)).equals(data);
const b = zlib.brotliDecompressSync(zlib.brotliCompressSync(data)).equals(data);
const s = zlib.zstdDecompressSync ? zlib.zstdDecompressSync(zlib.zstdCompressSync(data)).equals(data) : 'absent';
out('zlib', z && b && s === true ? 'ok' : `bad zlib=${z} brotli=${b} zstd=${s}`);

// fs.
fs.writeFileSync(path.join(tmp, 'f'), 'x');
out('fs', fs.readFileSync(path.join(tmp, 'f'), 'utf8') === 'x' ? 'ok' : 'bad');

// child_process.
out('child_process', execFileSync(process.execPath, ['-e', 'process.stdout.write("hi")']).toString() === 'hi' ? 'ok' : 'bad');

// Intl with full ICU data: a locale that is not English.
const fr = new Intl.NumberFormat('fr-FR').format(1234567.891);
const ja = new Intl.DateTimeFormat('ja-JP', { year: 'numeric', month: 'long', timeZone: 'UTC' }).format(new Date(Date.UTC(2026, 11, 1)));
const pl = new Intl.PluralRules('pl-PL').select(5);
out('intl_fr', JSON.stringify(fr));
out('intl_ja', JSON.stringify(ja));
out('intl_pl', pl);
out('intl', fr.replace(/\s/g, ' ') === '1 234 567,891' && ja === '2026年12月' && pl === 'many' ? 'ok' : 'bad');

// The native module, through createRequire.
const require = createRequire(import.meta.url);
const addon = require(process.argv[2]);
out('addon', addon.add(40, 2) === 42 ? 'ok' : 'bad');

// worker_threads.
const w = await new Promise((resolve, reject) => {
  const worker = new Worker('const { parentPort } = require("node:worker_threads"); parentPort.postMessage(6 * 7);', { eval: true });
  worker.once('message', resolve);
  worker.once('error', reject);
});
out('worker_threads', w === 42 ? 'ok' : 'bad');

// net: a local server over a Unix socket, one round trip.
const sock = path.join(tmp, 's');
const echoed = await new Promise((resolve, reject) => {
  const srv = net.createServer(c => c.pipe(c)).listen(sock, () => {
    const c = net.connect(sock, () => c.end('ping'));
    let got = '';
    c.on('data', d => { got += d; });
    c.on('close', () => { srv.close(); resolve(got); });
    c.on('error', reject);
  });
});
out('net', echoed === 'ping' ? 'ok' : 'bad');

fs.rmSync(tmp, { recursive: true });
out('done', 'yes');
