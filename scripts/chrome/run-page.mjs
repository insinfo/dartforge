// run-page.mjs DIR [OPTION...] [FILE]: runs DIR/main.js, or the module DIR/main.mjs when FILE is one, in a page of a headless Chrome of its own,
// as the SDK's test runner does (a script in an otherwise empty page). What the program
// prints goes to stdout, an uncaught error or rejection to stderr with exit 255. The page is
// done when it says `unittest-suite-success`, or once `main` has returned if it never asked to
// wait, and then only after its pending work: no timer, animation frame or request is left and
// nothing has happened for PAGE_QUIET milliseconds. The last line, `page: done`, says so, and
// no other end has it. (An `await` of `main` that never ends is not seen without asyncStart.)
// `/ws` echoes the messages of a WebSocket, as in the SDK's test server.
//
// CHROME: the browser; TEST_SDK: the directory that has `tests/`, served as /root_dart.
import { createServer } from 'node:http';
import { spawn } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, readFileSync, statSync, mkdtempSync, rmSync } from 'node:fs';
import { join, extname, normalize, sep } from 'node:path';

const dir = process.argv[2], sdk = process.env.TEST_SDK || '';
const chrome = process.env.CHROME || (process.platform === 'darwin'
  ? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome' : 'google-chrome');
const LIMIT = Number(process.env.PAGE_LIMIT || 40) * 1000;
const QUIET = Number(process.env.PAGE_QUIET || 1000);
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.mjs': 'text/javascript', '.css': 'text/css', '.json': 'application/json',
  '.png': 'image/png', '.ttf': 'font/ttf', '.txt': 'text/plain', '.xml': 'text/xml' };
// The modules of the development compilers and of dartdevc: main.mjs calls main.
const SCRIPT = process.argv.at(-1).endsWith('.mjs')
  ? `<script type="module">await import('./main.mjs'); console.debug('page-main-done');</script>` : '<script src="main.js" defer></script>';
const PAGE = `<!DOCTYPE html><html><head><meta http-equiv="X-UA-Compatible" content="IE=edge">
<meta name="dart.unittest" content="full-stack-traces"><title>Test</title></head><body>
<script>
// The work that the program has not done yet: what pageBusy counts.
(() => {
  const work = new Set();
  for (const [start, stop] of [['setTimeout', 'clearTimeout'], ['requestAnimationFrame', 'cancelAnimationFrame']]) {
    const [first, last] = [window[start], window[stop]];
    window[start] = (f, ...rest) => {
      if (typeof f !== 'function') return first.call(window, f, ...rest);
      const id = first.call(window, function () { work.delete(start + id); return f.apply(this, arguments); }, ...rest);
      work.add(start + id);
      return id;
    };
    window[stop] = (id) => { work.delete(start + id); last.call(window, id); };
  }
  window.pageBusy = () => work.size;
})();
window.dartPrint = (m) => console.log(String(m));
window.dartMainRunner = (main, args) => { main(args || []); console.debug('page-main-done'); };
window.addEventListener('message', (e) => { if (typeof e.data === 'string' && e.data.startsWith('unittest-suite')) console.debug('page-message:' + e.data); });
</script>
${SCRIPT}</body></html>`;

const server = createServer((q, r) => {
  const path = decodeURIComponent(new URL(q.url, 'http://x').pathname);
  if (path === '/' || path === '/test.html') { r.writeHead(200, { 'content-type': 'text/html; charset=utf-8' }); return r.end(PAGE); }
  if (path === '/favicon.ico') { r.writeHead(204); return r.end(); }
  const [base, rel] = path.startsWith('/root_dart/') ? [sdk, path.slice(10)] : [dir, path];
  const file = normalize(join(base, rel));
  if (!base || !file.startsWith(normalize(base) + sep) || !existsSync(file) || !statSync(file).isFile()) {
    r.writeHead(404); r.end();
    if (/^\/main\.m?js$/.test(path)) finish(125, 'no program: ' + path);
    return;
  }
  r.writeHead(200, { 'content-type': TYPES[extname(file)] || 'application/octet-stream', 'access-control-allow-origin': '*' });
  // `process` belongs to Node: the page catches the errors itself.
  r.end(path === '/main.mjs' ? readFileSync(file, 'utf8').replace(/^process\.on\([^]*?\n\}\);\n/, '') : readFileSync(file));
});
// The echo of `/ws`: short text frames are enough for the test of the SDK. `close-with-error`
// closes with a reserved code, which the page receives as an error.
server.on('upgrade', (q, connection) => {
  const key = createHash('sha1').update(q.headers['sec-websocket-key'] + '258EAFA5-E914-47DA-95CA-C5AB0DC85B11').digest('base64');
  connection.write(`HTTP/1.1 101 Switching Protocols\r\nUpgrade: websocket\r\nConnection: Upgrade\r\nSec-WebSocket-Accept: ${key}\r\n\r\n`);
  const reply = (code, body) => connection.write(Buffer.concat([Buffer.from([0x80 | code, body.length]), body]));
  let rest = Buffer.alloc(0);
  connection.on('error', () => {});
  connection.on('data', (d) => {
    rest = Buffer.concat([rest, d]);
    while (rest.length >= 6 && rest.length >= 6 + (rest[1] & 127)) {
      const length = rest[1] & 127, mask = rest.subarray(2, 6), body = Buffer.from(rest.subarray(6, 6 + length)).map((b, i) => b ^ mask[i % 4]);
      const code = rest[0] & 15;
      rest = rest.subarray(6 + length);
      if (code === 8) { reply(8, body); return connection.end(); }
      if (code === 1) body.toString() === 'close-with-error' ? reply(8, Buffer.from([1004 >> 8, 1004 & 255])) : reply(1, body);
    }
  });
});
await new Promise((ok) => server.listen(0, '127.0.0.1', ok));

const profile = mkdtempSync(join(dir, 'profile-'));
const browser = spawn(chrome, ['--headless=new', '--no-sandbox', '--no-first-run', '--no-default-browser-check',
  '--disable-extensions', '--disable-background-networking', '--disable-component-update', '--disable-sync',
  '--autoplay-policy=no-user-gesture-required', '--use-mock-keychain', '--disable-popup-blocking', '--password-store=basic',
  '--window-size=1024,768', '--user-data-dir=' + profile, '--remote-debugging-port=0', 'about:blank'],
  { stdio: ['ignore', 'ignore', 'pipe'] });
const finish = async (code, text) => {
  if (text) process.stderr.write(text.endsWith('\n') ? text : text + '\n');
  const gone = new Promise((ok) => browser.once('exit', ok));
  browser.kill('SIGKILL');
  await Promise.race([gone, new Promise((ok) => setTimeout(ok, 3000))]);
  try { rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 100 }); } catch {}
  process.exit(code);
};
// The time in the output: two compilers that both gave no answer are not equal.
setTimeout(() => { process.stdout.write(`no answer from the page, ${process.hrtime.bigint()}\n`); finish(124, 'the page did not finish in ' + LIMIT / 1000 + ' s'); }, LIMIT);
const address = await new Promise((ok, no) => {
  let text = '';
  browser.stderr.on('data', (d) => { text += d; const m = /ws:\/\/\S+/.exec(text); if (m) ok(m[0]); });
  browser.on('error', no); browser.on('exit', () => no(new Error('Chrome ended: ' + text.slice(-500))));
}).catch((e) => finish(125, String(e)));

const socket = new WebSocket(address);
await new Promise((ok) => socket.addEventListener('open', ok));
let id = 0; const waiting = new Map();
const send = (method, params = {}, sessionId) => new Promise((ok) => { waiting.set(++id, ok); socket.send(JSON.stringify({ id, method, params, sessionId })); });
let waits = false, settling = false, failed = false, active = Date.now();
const requests = new Set();
const value = (o) => o.value !== undefined ? String(o.value) : o.description || String(o.unserializableValue || o.type);
const fail = (text) => { if (!failed) { failed = true; setTimeout(() => finish(255, text), 150); } };
const settle = async (sessionId) => {
  if (settling) return;
  for (settling = true; ;) {
    await new Promise((ok) => setTimeout(ok, 50));
    const { result } = await send('Runtime.evaluate', { expression: 'window.pageBusy()', returnByValue: true }, sessionId);
    if (failed) return;
    if (result?.result?.value !== 0 || requests.size) active = Date.now();
    else if (Date.now() - active >= QUIET) { process.stdout.write('page: done\n'); return finish(0); }
  }
};
socket.addEventListener('message', ({ data }) => {
  const m = JSON.parse(data);
  if (m.id) { waiting.get(m.id)?.(m); waiting.delete(m.id); return; }
  active = Date.now();
  if (m.method === 'Runtime.consoleAPICalled') {
    const text = m.params.args.map(value).join(' ');
    if (m.params.type === 'debug' && text === 'page-main-done') { setTimeout(() => { if (!waits) settle(m.sessionId); }, 300); return; }
    const message = m.params.type === 'debug' && text.startsWith('page-message:') ? text.slice(13) : text;
    if (message === 'unittest-suite-wait-for-done') waits = true;
    if (message.startsWith('unittest-suite-success') || message === 'unittest-suite-done') { process.stdout.write('unittest-suite-success\n'); settle(m.sessionId); return; }
    if (message.startsWith('unittest-suite-fail')) return fail(message);
    if (m.params.type !== 'debug') process.stdout.write(text + '\n');
  } else if (m.method === 'Runtime.exceptionThrown') {
    const x = m.params.exceptionDetails, e = x.exception;
    const inner = e?.preview?.properties?.find((p) => p.name === 'dartException' || p.name === 'message');
    fail('Unhandled exception:\n' + (e?.description || (e && value(e)) || x.text) + (inner ? '\n' + inner.value : ''));
  } else if (m.method === 'Network.requestWillBeSent') requests.add(m.params.requestId);
  else if (m.method === 'Network.loadingFinished' || m.method === 'Network.loadingFailed') requests.delete(m.params.requestId);
  else if (m.method === 'Page.javascriptDialogOpening') send('Page.handleJavaScriptDialog', { accept: true }, m.sessionId);
});
const { result: { targetId } } = await send('Target.createTarget', { url: 'about:blank' });
const { result: { sessionId } } = await send('Target.attachToTarget', { targetId, flatten: true });
await Promise.all([send('Runtime.enable', {}, sessionId), send('Page.enable', {}, sessionId), send('Network.enable', {}, sessionId)]);
await send('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/test.html` }, sessionId);
