// In-page port of the flows of ngx_next's e2e/lib/src/apps/*.dart, for browsers
// Playwright cannot drive. Only ES2017, so that it runs in Safari 11.
'use strict';
const TIMEOUT = +(new URLSearchParams(location.search).get('timeout') || 90000);
let win, doc, snaps, variant, frame;
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const norm = (s) => String(s).replace(/\s+/g, ' ').trim();
const fail = (m) => { throw new Error('FLOW: ' + m); };
const post = (path, body) => fetch(path, {method: 'POST', body: JSON.stringify(body)});
const getJson = (path) => fetch(path).then((r) => r.json());

function all(selector) {
  const m = / >> nth=(\d+)$/.exec(selector);
  const list = Array.from(win.document.querySelectorAll(m ? selector.slice(0, m.index) : selector));
  return m ? list.slice(+m[1], +m[1] + 1) : list;
}
async function until(check, describe) {
  const end = Date.now() + TIMEOUT;
  for (;;) {
    if (check()) return;
    if (win.__errs && win.__errs.some((e) => e.includes('SyntaxError'))) fail('the script did not parse');
    if (Date.now() > end) fail(describe());
    await sleep(50);
  }
}
async function one(selector) {
  await until(() => { const e = all(selector)[0]; return e && !e.disabled; }, () => 'no enabled element ' + selector);
  return all(selector)[0];
}
// rAF may be throttled in a background window, so a timer bounds each wait.
const frameTick = () => new Promise((r) => { let done = false; const f = () => { if (!done) { done = true; r(); } }; win.requestAnimationFrame(f); setTimeout(f, 250); });
async function settle() {
  for (let round = 0; round < 2; round++) {
    await frameTick(); await frameTick(); await sleep(0);
    if (round) break;
    if (win.document.getAnimations) {
      for (let i = 0; i < 200; i++) {
        const running = win.document.getAnimations({subtree: true}).filter((a) => a.playState === 'running' || a.playState === 'pending');
        if (!running.length) break;
        await Promise.race([Promise.all(running.map((a) => a.finished.catch(() => null))), sleep(3000)]);
        await frameTick();
      }
    } else await sleep(700); // no way to ask for running animations: longer than any of the apps
  }
}
const mouse = (e, type) => e.dispatchEvent(new win.MouseEvent(type, {bubbles: true, cancelable: true, composed: true, view: win, detail: 1}));
const key = (e, type, k) => {
  const code = k === 'Enter' ? 13 : k.toUpperCase().charCodeAt(0);
  return e.dispatchEvent(new win.KeyboardEvent(type, {key: k, code: k === 'Enter' ? 'Enter' : 'Key' + k.toUpperCase(), keyCode: code, which: code, bubbles: true, cancelable: true, composed: true}));
};
// An unfocused window changes activeElement without firing focus/blur: fire what did not come.
function moveFocus(e, on) {
  const type = on ? 'focus' : 'blur', bubbling = on ? 'focusin' : 'focusout';
  if (on === (win.document.activeElement === e)) return;
  if (on && win.document.activeElement && win.document.activeElement !== win.document.body) moveFocus(win.document.activeElement, false);
  let fired = false;
  const seen = () => { fired = true; };
  e.addEventListener(type, seen, true);
  if (on) e.focus(); else e.blur();
  e.removeEventListener(type, seen, true);
  if (!fired) { e.dispatchEvent(new win.FocusEvent(type)); e.dispatchEvent(new win.FocusEvent(bubbling, {bubbles: true})); }
}
async function rawClick(s) {
  const e = await one(s);
  if (e.scrollIntoView) e.scrollIntoView();
  mouse(e, 'mousedown');
  const f = e.closest('input,button,select,textarea,a[href],[tabindex]');
  if (f) moveFocus(f, true); else if (win.document.activeElement && win.document.activeElement !== win.document.body) moveFocus(win.document.activeElement, false);
  mouse(e, 'mouseup');
  e.click();
}
const click = async (s) => { await rawClick(s); await settle(); };
const setValue = (e, v) => {
  const proto = e.tagName === 'TEXTAREA' ? win.HTMLTextAreaElement : e.tagName === 'SELECT' ? win.HTMLSelectElement : win.HTMLInputElement;
  Object.getOwnPropertyDescriptor(proto.prototype, 'value').set.call(e, v);
};
const input = (e) => e.dispatchEvent(new win.Event('input', {bubbles: true, composed: true}));
async function fill(s, v) { const e = await one(s); moveFocus(e, true); setValue(e, v); input(e); await settle(); }
async function type(s, v) {
  const e = await one(s); moveFocus(e, true);
  for (const c of v) { if (key(e, 'keydown', c)) { key(e, 'keypress', c); setValue(e, e.value + c); input(e); } key(e, 'keyup', c); }
  await settle();
}
async function press(s, k) {
  const e = await one(s); moveFocus(e, true);
  const go = key(e, 'keydown', k) && key(e, 'keypress', k);
  if (go && k === 'Enter' && e.form) {
    const b = e.form.querySelector('button:not([type]),button[type=submit],input[type=submit]');
    if (b) b.click(); else e.form.dispatchEvent(new win.Event('submit', {bubbles: true, cancelable: true}));
  }
  key(e, 'keyup', k); await settle();
}
const check = async (s) => { const e = await one(s); if (!e.checked) await rawClick(s); await settle(); };
async function select(s, v) {
  const e = await one(s); moveFocus(e, true); setValue(e, v); input(e);
  e.dispatchEvent(new win.Event('change', {bubbles: true})); await settle();
}
const blur = async (s) => { moveFocus(await one(s), false); await settle(); };
const text = async (s, want) => {
  const re = want instanceof RegExp; const w = re ? want : norm(want); let last = '<missing>';
  await until(() => { const e = all(s)[0]; if (!e) return false; last = norm(e.textContent); return re ? w.test(last) : last === w; },
    () => 'expected text of ' + s + ' to be "' + w + '", got "' + last + '"');
};
const count = (s, n) => until(() => all(s).length === n, () => 'expected ' + n + ' x ' + s + ', found ' + all(s).length);
const path = (p) => until(() => win.location.pathname === p, () => 'expected path ' + p + ', at ' + win.location.pathname);
const title = (t) => until(() => win.document.title === t, () => 'expected title ' + t + ', got ' + win.document.title);
const back = async () => { win.history.back(); await sleep(150); await settle(); };
const forward = async () => { win.history.forward(); await sleep(150); await settle(); };
const parts = async () => (await getJson('/__requests')).some((p) => p.endsWith('.part.js'));
async function open(p) {
  await new Promise((resolve) => { frame.onload = resolve; frame.src = p; });
  win = frame.contentWindow; await settle();
}

function dom() {
  const SKIP = ['SCRIPT', 'STYLE', 'LINK', 'TEMPLATE', 'NOSCRIPT'];
  const DROP = ['ng-version', 'ng-server-context', 'ngh', 'ngskiphydration', 'jsaction', 'ngb', 'ng-app-id'];
  const drop = (n) => DROP.includes(n) || /^(_ngcontent-|_nghost-|ng-reflect-)/.test(n);
  const probe = win.document.createElement('div');
  const style = (s) => { probe.setAttribute('style', s); return probe.style.cssText.split(';').map((d) => d.trim()).filter((d) => d).sort().join('; '); };
  const lines = [];
  const walk = (parent, depth) => {
    let t = null;
    const flush = () => { if (t !== null) { const s = norm(t); if (s) lines.push('  '.repeat(depth) + JSON.stringify(s)); t = null; } };
    for (const n of Array.from(parent.childNodes)) {
      if (n.nodeType === 3) { t = (t === null ? '' : t) + n.data; continue; }
      if (n.nodeType !== 1 || SKIP.includes(n.tagName)) continue;
      flush();
      const attrs = [], tag = n.tagName.toLowerCase(), control = ['input', 'select', 'textarea'].includes(tag);
      for (const a of Array.from(n.attributes)) {
        if (drop(a.name)) continue;
        let v = a.value;
        if (a.name === 'class') v = Array.from(new Set(v.split(/\s+/).filter((c) => c))).sort().join(' ');
        if (a.name === 'style') v = style(v);
        if ((a.name === 'checked' || a.name === 'selected') && (tag === 'input' || tag === 'option')) continue;
        if (a.name === 'value' && control) continue;
        if ((a.name === 'class' || a.name === 'style') && !v) continue;
        attrs.push(a.name + '=' + JSON.stringify(v));
      }
      if (control) {
        attrs.push(n.type === 'checkbox' || n.type === 'radio' ? ':checked=' + n.checked : ':value=' + JSON.stringify(n.value));
        if (n.disabled) attrs.push(':disabled');
      }
      if (tag === 'option' && n.selected) attrs.push(':selected');
      lines.push('  '.repeat(depth) + '<' + tag + (attrs.length ? ' ' + attrs.sort().join(' ') : '') + '>');
      if (n.shadowRoot) { lines.push('  '.repeat(depth + 1) + '#shadow-root'); walk(n.shadowRoot, depth + 2); }
      walk(n, depth + 1);
    }
    flush();
  };
  walk(win.document.body, 0);
  return lines.join('\n');
}
const snap = async (name) => { await settle(); snaps[name] = dom(); };
const height = () => win.getComputedStyle(win.document.querySelector('#panel')).height;
// dartforge-dev and its diagnosis copies compile one module without part files.
const splits = () => !variant.startsWith('dartforge-dev');

const FLOWS = {
  showcase: {
    async initial() {
      await open('/'); await count('app-todo-list li', 3);
      await text('.summary', '2 items left · showing all'); await text('#counter .value', '0'); await text('.log', 'effect: count is 0');
      await text('#p-date', 'Friday, March 15, 2024 · 13:45:30 · Mar 15, 2024, 1:45:30 PM');
      await text('#p-currency', '$1,234.50 · €1,234.50 · BRL1,234.50'); await count('.placeholder', 1); await snap('initial');
    },
    async todos() {
      await open('/'); await fill('#new-todo', 'Buy milk'); await press('#new-todo', 'Enter');
      await fill('#new-todo', 'Walk the dog'); await click('#add-todo'); await count('app-todo-list li', 5);
      await text('app-todo-list li:nth-child(5) .text', '5. Walk the dog'); await text('.summary', '4 items left · showing all');
      await click('app-todo-list li:nth-child(1) .toggle'); await text('.summary', '3 items left · showing all');
      await click('app-todo-list li:nth-child(3) .text'); await count('app-todo-list li.hl-on', 2); await snap('edited');
      await click('.filter:nth-child(3)'); await count('app-todo-list li', 2); await text('.summary', '3 items left · showing done'); await snap('filter-done');
      await click('.filter:nth-child(2)'); await count('app-todo-list li', 3);
      for (let i = 0; i < 3; i++) await click('app-todo-list li:nth-child(1) .remove');
      await count('app-todo-list li.empty', 1); await text('.summary', 'All done! · showing active'); await snap('empty');
    },
    async counter() {
      await open('/'); for (let i = 0; i < 3; i++) await click('#counter .inc');
      await text('#counter .value', '3'); await click('#step'); await click('#counter .inc');
      await text('.info', 'count=8 doubled=16 parity=even'); await text('#counter small', 'step 5'); await snap('step-5');
      for (let i = 0; i < 2; i++) await click('#counter .dec');
      await text('#counter .value', '-2'); await count('app-counter.negative', 1); await text('.log li:last-child', 'effect: count is -2'); await snap('negative');
      await click('#reset'); await text('.info', 'count=0 doubled=0 parity=even');
    },
    async projection() {
      await open('/'); await count('#card-2 .more', 0); await click('#expand');
      await text('#card-2 .more', 'More content, shown on demand.'); await text('#card-1 footer', 'footer: one'); await text('#card-2 footer', 'No footer.');
      const root = win.document.querySelector('app-shadow').shadowRoot, box = root && root.querySelector('.box');
      if (!box || box.textContent !== 'shadow ') fail('shadow root content: ' + (box && box.textContent));
      await snap('expanded');
    },
    async defer() {
      await open('/'); if (splits() && await parts()) fail('part file loaded before the trigger');
      await text('.placeholder', 'Heavy component not loaded.'); await click('#load-heavy'); await count('#heavy .cell', 12);
      await text('#heavy .heavy', /^Heavy component loaded \(12 rows\)/); if (splits() && !await parts()) fail('no part file loaded'); await snap('loaded');
    },
  },
  forms: {
    async initial() {
      await open('/'); await text('#td-state', 'valid=false dirty=false touched=false plan=free');
      await text('#rf-state', 'status=INVALID pristine=true submits=0'); await text('#sf-state', 'valid=false touched=false dirty=false'); await snap('initial');
    },
    async 'template-driven'() {
      await open('/'); await click('#td-name'); await blur('#td-name'); await text('#td-name-error', 'Name is required.');
      await fill('#td-name', 'Al'); await text('#td-name-error', 'Name needs at least 3 characters.');
      await fill('#td-email', 'not-an-email'); await text('#td-email-error', 'Email is not valid.'); await snap('errors');
      await fill('#td-name', ''); await type('#td-name', 'Alice'); await fill('#td-email', 'alice@example.com');
      await count('#td-name-error', 0); await count('#td-email-error', 0);
      await check('#td-news'); await select('#td-plan', 'pro'); await check('#td-size-m');
      await text('#td-state', 'valid=true dirty=true touched=true plan=pro'); await click('#td-submit');
      await text('#td-result', '{ "name": "Alice", "email": "alice@example.com", "newsletter": true, "plan": "pro", "size": "m" }'); await snap('submitted');
    },
    async reactive() {
      await open('/'); await fill('#rf-user', 'bo'); await text('#rf-user-error', 'User needs at least 3 characters.');
      await fill('#rf-user', 'bob'); await fill('#rf-pass', 'secret'); await fill('#rf-confirm', 'secreT'); await text('#rf-mismatch', 'Passwords do not match.');
      await click('#rf-add-tag'); await click('#rf-add-tag'); await fill('.tag:nth-child(2) .rf-tag', 'web'); await fill('.tag:nth-child(3) .rf-tag', 'wasm'); await snap('mismatch');
      await fill('#rf-confirm', 'secret'); await click('.tag:nth-child(1) .rm-tag'); await count('.rf-tag', 2);
      await text('#rf-state', 'status=VALID pristine=false submits=0'); await click('#rf-submit'); await text('#rf-state', 'status=VALID pristine=false submits=1');
      await text('#rf-value', '{ "username": "bob", "password": "secret", "confirm": "secret", "tags": [ "web", "wasm" ] }'); await snap('submitted');
      await click('#rf-reset'); await text('#rf-state', 'status=INVALID pristine=true submits=0');
      await text('#rf-value', '{ "username": null, "password": null, "confirm": null, "tags": [ null, null ] }'); await snap('reset');
    },
    async 'signal-forms'() {
      await open('/'); await count('.sf-name-error', 1); await fill('#sf-name', 'Jo'); await text('.sf-name-error', 'name: minLength');
      await fill('#sf-email', 'jo@'); await text('.sf-email-error', 'email: email'); await fill('#sf-age', '15'); await blur('#sf-age'); await text('.sf-age-error', 'age: min');
      await text('#sf-value', '{ "name": "Jo", "email": "jo@", "age": 15 }'); await snap('errors');
      await fill('#sf-name', 'Joan'); await fill('#sf-email', 'joan@example.com'); await fill('#sf-age', '30'); await count('.error', 0);
      await text('#sf-state', 'valid=true touched=true dirty=true'); await snap('valid');
    },
  },
  router: {
    async navigation() {
      await open('/'); await count('a.hero-link', 4); await title('Heroes'); await count('#nav-home.active', 1); await snap('home');
      win.__e2eNoReload = true; await click('a.hero-link >> nth=1'); await path('/heroes/2');
      await text('#hero-name', 'BOMBASTO'); await text('#hero-power', 'Power: bombs'); await title('Hero'); await count('nav a.active', 0);
      if (win.__e2eNoReload !== true) fail('the routerLink click reloaded the page'); await snap('detail');
      await back(); await path('/'); await count('a.hero-link', 4); await forward(); await path('/heroes/2'); await text('#hero-name', 'BOMBASTO');
      await click('#back'); await path('/'); await click('#nav-missing'); await text('#not-found', 'Nothing at this address.');
      await title('Not found'); await count('#nav-missing.active', 1); await snap('not-found');
    },
    async search() {
      await open('/'); await fill('#search', 'o'); await press('#search', 'Enter'); await path('/search'); await text('h1', 'Search "o"');
      await text('#result-count', '3 result(s)'); await snap('results'); await click('#nav-search'); await text('#result-count', '1 result(s)');
      await count('#nav-search.active', 1); await back(); await text('#result-count', '3 result(s)');
    },
    async guard() {
      await open('/'); if (splits() && await parts()) fail('the lazy route was loaded before navigating to it');
      await click('#nav-admin'); await path('/login'); await text('.muted', 'You need to log in to see /admin.'); await snap('login');
      await click('#login'); await path('/admin'); await text('#admin-info', 'Admin area: 4 heroes managed.'); await title('Admin');
      if (splits() && !await parts()) fail('no part file loaded'); await snap('admin');
      await click('#logout'); await click('#nav-home'); await click('#nav-admin'); await path('/login');
    },
    async http() {
      await open('/heroes/3'); await text('#hero-name', 'MAGNETA'); await fill('#hero-edit', 'Magnetic'); await click('#hero-save');
      await text('#hero-saved', 'Saved.'); await text('#hero-name', 'MAGNETIC'); await snap('saved');
      await open('/'); await text('a.hero-link >> nth=2', '3 · Magnetic'); await open('/heroes/999'); await text('#hero-error', 'Hero 999 not found (404)'); await snap('error');
    },
  },
  extras: {
    async initial() {
      await open('/'); await text('h1', 'Extras'); await text('#i18n h2', 'Internationalisation'); await text('#greeting', 'Bonjour Marie, bon retour !');
      await text('#cart', 'Votre panier est vide'); await text('#add-cart', 'Ajouter');
      if (all('#add-cart')[0].title !== 'Ajouter un article') fail('title ' + all('#add-cart')[0].title);
      await text('#fr-date', 'vendredi 15 mars 2024 · 15/03/2024 13:45'); await text('#fr-number', '1 234 567,89 · 1 234,50 €');
      await text('#timer-content', 'loaded after a timer'); await text('#anim-done', 'transitions done: 1'); await snap('initial');
    },
    async 'i18n-plural'() {
      await open('/'); await click('#add-cart'); await text('#cart', 'Un article dans votre panier'); await click('#add-cart'); await click('#add-cart');
      await text('#cart', '3 articles dans votre panier'); await snap('three');
    },
    async animations() {
      await open('/'); await rawClick('#toggle'); await count('#fading.fade-in', 1); await settle(); await count('#fading', 1); await count('#fading.fade-in', 0);
      await rawClick('#toggle'); await count('#fading.fade-out', 1); await settle(); await count('#fading', 0);
      await click('#add-item'); await click('#add-item'); await count('#items li', 4); await text('#items li >> nth=3', 'item 2');
      await rawClick('#remove-item'); await count('#items li.fade-out', 1); await settle(); await count('#items li', 3); await text('#items li >> nth=0', 'beta');
      await click('#open'); await text('#anim-done', 'transitions done: 2'); await text('#open', 'close');
      await until(() => height() === '60px', () => 'open panel height ' + height()); await snap('open');
      await click('#open'); await text('#anim-done', 'transitions done: 3'); await until(() => height() === '20px', () => 'closed panel height ' + height());
    },
    async blocks() {
      await open('/'); await text('#timer-content', 'loaded after a timer'); await text('#when', /^not ready/); await click('#ready');
      await text('#lazy .lazy', 'lazy panel (3 items)'); if (splits() && !await parts()) fail('no part file loaded');
      await text('#risky', 'all good'); await click('#break'); await count('#risky', 0); await text('#caught', 'caught: Bad state: the component broke'); await snap('loaded');
    },
  },
};

(async () => {
  const params = new URLSearchParams(location.search);
  await post('/__result', {kind: 'browser', userAgent: navigator.userAgent, cores: navigator.hardwareConcurrency});
  for (const v of params.get('variants').split(',')) for (const app of Object.keys(FLOWS)) {
    if (params.get('apps') && !params.get('apps').split(',').includes(app)) continue;
    let broken = 0, told = false;
    const only = params.get('flows') && params.get('flows').split(',');
    for (const name of Object.keys(FLOWS[app])) for (let attempt = 1; attempt <= 3; attempt++) {
      if (only && !only.includes(name)) break;
      if (broken === 2) { if (attempt === 1 && !told) { told = true; await post('/__result', {kind: 'skipped', variant: v, app, reason: 'two flows failed before the first snapshot'}); } break; }
      variant = v; snaps = {}; win = null;
      await fetch('/__select?app=' + app + '&variant=' + v);
      try { localStorage.clear(); sessionStorage.clear(); } catch (e) { /* storage denied */ }
      if (frame) frame.remove();
      frame = document.createElement('iframe'); document.body.appendChild(frame);
      const start = performance.now();
      let error = null;
      try { await FLOWS[app][name](); } catch (e) { error = String(e && e.message || e); }
      let errors = [];
      try { errors = win.__errs.slice(0, 8); } catch (e) { errors = ['no page: ' + e]; }
      const parse = errors.some((e) => e.includes('SyntaxError'));
      await post('/__result', {kind: 'flow', attempt, variant: v, app, flow: name, ok: !error, error, errors, ms: Math.round(performance.now() - start), snaps});
      // A slow machine is not a defect: a failure is repeated, except when the script did not even parse.
      if (!error) break;
      if (parse || attempt === 3) { if (!Object.keys(snaps).length) broken++; break; }
    }
  }
  document.title = 'done';
  await post('/__done', {});
})().catch((e) => post('/__result', {kind: 'driver-error', error: String(e && e.stack || e)}).then(() => post('/__done', {})));
