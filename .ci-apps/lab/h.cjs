const on = process.on; process.on = function(n, f) { return n === 'uncaughtException' && String(f).includes('Unhandled') ? this : on.call(this, n, f); };
const show = (e) => console.log(JSON.stringify([e.message, e.stack.split('\n    at ')[0].slice(0, 60), e.stack.includes('\n    at ')]));
process.on('uncaughtException', show); process.on('unhandledRejection', show); globalThis.self = globalThis;
