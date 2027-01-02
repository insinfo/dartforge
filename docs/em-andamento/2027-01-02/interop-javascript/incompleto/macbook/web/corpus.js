// Runs every program of WWW/_corpus/<set>/ (list.json) in an iframe and posts what it printed.
'use strict';
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const QUIET = +(new URLSearchParams(location.search).get('quiet') || 400);
const post = (path, body) => fetch(path, {method: 'POST', body: JSON.stringify(body)});
async function run(set, name) {
  const f = document.createElement('iframe');
  // Firefox replaces the first about:blank document once its load event has run.
  await new Promise((r) => { f.onload = r; document.body.appendChild(f); setTimeout(r, 1000); });
  const w = f.contentWindow, d = w.document, out = [];
  let last = Date.now(), loaded = false;
  const add = (s) => { last = Date.now(); if (out.length < 3000) out.push(String(s)); };
  w.console.log = add;
  w.addEventListener('error', (e) => { add('[error] ' + (e.message || 'load')); });
  w.addEventListener('unhandledrejection', (e) => { add('[rejection] ' + e.reason); });
  const s = d.createElement('script');
  s.src = '/__corpus/' + set + '/' + name + '/main.js';
  s.onload = s.onerror = () => { loaded = true; last = Date.now(); };
  (d.body || d.documentElement).appendChild(s);
  const start = Date.now();
  while ((!loaded || Date.now() - last < QUIET) && Date.now() - start < 30000) await sleep(40);
  f.remove();
  return out;
}
(async () => {
  const set = new URLSearchParams(location.search).get('set');
  const only = new URLSearchParams(location.search).get('only');
  await post('/__result', {kind: 'browser', userAgent: navigator.userAgent});
  let names = await fetch('/__corpus/' + set + '/list.json').then((r) => r.json());
  if (only) names = names.filter((n) => only.split(',').includes(n));
  for (const n of names) await post('/__result', {kind: 'program', name: n, out: await run(set, n)});
  document.title = 'done';
  await post('/__done', {});
})().catch((e) => post('/__result', {kind: 'driver-error', error: String(e && e.stack || e)}).then(() => post('/__done', {})));
