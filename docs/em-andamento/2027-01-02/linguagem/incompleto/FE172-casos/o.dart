// ignore_for_file: unused_element
class P { final Object? p; const P(this.p); static const n = 1; }
class Q {}
int y = 1;
const a = '${Q()}';
const b = '${const P(1)}';
const c = '${const [1].length}';
const d = '${1 ~/ 0}';
const e = '${[y]}';
const f = '${y}';
const g = '${P.n} ${{1, 1}}';
const h = '${<int, int>{1: 1, 1: 2}}';
const i = '${(1,)}';
const j = '${(1 ~/ 0,)}';
const k = '${const ([1],)}';
const l = P('${[1]}');
@P('${[1]}') class R {}
@P('${Q()}') class S {}
void u([Object? a = '${[1]}', Object? b = const ['${[1]}']]) {}
const m = '${'${[1]}'}';
const n = '${true ? [1] : 1}';
const o = '${P.new}';
const r = [if (true) '${[1]}'];
void main() { switch ('' as dynamic) { case '${[1]}': case const P('${[1]}'): } const q = '${P(1)}'; }
