// run-page.mjs DIR [ignored…]: runs DIR/main.js in a page of a headless Chrome of its own,
// as the SDK's test runner does (a script in an otherwise empty page). What the program
// prints goes to stdout, an uncaught error to stderr with exit 255. The page is done when
// it says `unittest-suite-success`, or once `main` has returned if it never asked to wait.
//
// CHROME: the browser; TEST_SDK: the directory that has `tests/`, served as /root_dart.
import { createServer } from 'node:http';
import { spawn } from 'node:child_process';
import { existsSync, readFileSync, statSync, mkdtempSync, rmSync } from 'node:fs';
import { join, extname, normalize, sep } from 'node:path';

const dir = process.argv[2], sdk = process.env.TEST_SDK || '';
const chrome = process.env.CHROME || (process.platform === 'darwin'
  ? '/Applications/Google Chrome.app/Contents/MacOS/Google Chrome' : 'google-chrome');
const LIMIT = Number(process.env.PAGE_LIMIT || 40) * 1000;
const TYPES = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.json': 'application/json',
  '.png': 'image/png', '.ttf': 'font/ttf', '.txt': 'text/plain', '.xml': 'text/xml' };
const PAGE = `<!DOCTYPE html><html><head><meta http-equiv="X-UA-Compatible" content="IE=edge">
<meta name="dart.unittest" content="full-stack-traces"><title>Test</title></head><body>
<script>
window.dartPrint = (m) => console.log(String(m));
window.dartMainRunner = (main, args) => { main(args || []); console.debug('page-main-done'); };
window.addEventListener('message', (e) => { if (typeof e.data === 'string' && e.data.startsWith('unittest-suite')) console.debug('page-message:' + e.data); });
</script>
<script src="main.js" defer></script></body></html>`;

const server = createServer((q, r) => {
  const path = decodeURIComponent(new URL(q.url, 'http://x').pathname);
  if (path === '/' || path === '/test.html') { r.writeHead(200, { 'content-type': 'text/html; charset=utf-8' }); return r.end(PAGE); }
  if (path === '/favicon.ico') { r.writeHead(204); return r.end(); }
  const [base, rel] = path.startsWith('/root_dart/') ? [sdk, path.slice(10)] : [dir, path];
  const file = normalize(join(base, rel));
  if (!base || !file.startsWith(normalize(base) + sep) || !existsSync(file) || !statSync(file).isFile()) { r.writeHead(404); return r.end(); }
  r.writeHead(200, { 'content-type': TYPES[extname(file)] || 'application/octet-stream', 'access-control-allow-origin': '*' });
  r.end(readFileSync(file));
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
setTimeout(() => finish(124, 'the page did not finish in ' + LIMIT / 1000 + ' s'), LIMIT);
const address = await new Promise((ok, no) => {
  let text = '';
  browser.stderr.on('data', (d) => { text += d; const m = /ws:\/\/\S+/.exec(text); if (m) ok(m[0]); });
  browser.on('error', no); browser.on('exit', () => no(new Error('Chrome ended: ' + text.slice(-500))));
}).catch((e) => finish(125, String(e)));

const socket = new WebSocket(address);
await new Promise((ok) => socket.addEventListener('open', ok));
let id = 0; const waiting = new Map();
const send = (method, params = {}, sessionId) => new Promise((ok) => { waiting.set(++id, ok); socket.send(JSON.stringify({ id, method, params, sessionId })); });
let waits = false, returned = false, ending = null;
const value = (o) => o.value !== undefined ? String(o.value) : o.description || String(o.unserializableValue || o.type);
const end = (code, text) => { ending ??= setTimeout(() => finish(code, text), code ? 0 : 150); };
socket.addEventListener('message', ({ data }) => {
  const m = JSON.parse(data);
  if (m.id) { waiting.get(m.id)?.(m); waiting.delete(m.id); return; }
  if (m.method === 'Runtime.consoleAPICalled') {
    const text = m.params.args.map(value).join(' ');
    if (m.params.type === 'debug' && text === 'page-main-done') { returned = true; setTimeout(() => { if (!waits) end(0); }, 300); return; }
    const message = m.params.type === 'debug' && text.startsWith('page-message:') ? text.slice(13) : text;
    if (message === 'unittest-suite-wait-for-done') waits = true;
    if (message.startsWith('unittest-suite-success') || message === 'unittest-suite-done') { process.stdout.write('unittest-suite-success\n'); return end(0); }
    if (message.startsWith('unittest-suite-fail')) return end(255, message);
    if (m.params.type !== 'debug') process.stdout.write(text + '\n');
  } else if (m.method === 'Runtime.exceptionThrown') {
    const x = m.params.exceptionDetails, e = x.exception;
    const inner = e?.preview?.properties?.find((p) => p.name === 'dartException' || p.name === 'message');
    end(255, 'Unhandled exception:\n' + (e?.description || (e && value(e)) || x.text) + (inner ? '\n' + inner.value : ''));
  } else if (m.method === 'Page.javascriptDialogOpening') send('Page.handleJavaScriptDialog', { accept: true }, m.sessionId);
});
const { result: { targetId } } = await send('Target.createTarget', { url: 'about:blank' });
const { result: { sessionId } } = await send('Target.attachToTarget', { targetId, flatten: true });
await Promise.all([send('Runtime.enable', {}, sessionId), send('Page.enable', {}, sessionId)]);
await send('Page.navigate', { url: `http://127.0.0.1:${server.address().port}/test.html` }, sessionId);
