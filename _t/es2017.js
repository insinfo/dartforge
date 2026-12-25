// es2017.js FILE...: parses each file with acorn limited to ECMAScript 2017 (regular expressions included). Exit 1 if one does not parse.
'use strict';
const fs = require('fs'), path = require('path');
const acorn = require(path.join(__dirname, 'acorn.js'));
let ok = 0, bad = [];
for (const f of process.argv.slice(2)) {
  try { acorn.parse(fs.readFileSync(f, 'utf8'), {ecmaVersion: 2017, sourceType: 'script'}); ok++; } catch (e) { bad.push(path.basename(path.dirname(f)) + '/' + path.basename(f) + ': ' + e.message); }
}
console.log(ok + ' file(s) parse as ES2017' + (bad.length ? '; ' + bad.length + ' do not: ' + bad.slice(0, 5).join('; ') : ''));
process.exit(bad.length ? 1 : 0);
