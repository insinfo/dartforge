# H82: writes that change nothing, or whose callback logs, on constant, unmodifiable and fixed-length collections
RL=["const <int>[]","const [1, 2]","List<int>.unmodifiable([])","List.unmodifiable([1, 2])","List<int>.filled(0, 0)","List.filled(2, 1)","UnmodifiableListView<int>([])","UnmodifiableListView([1, 2])","Uint8List(0)","Uint8List.fromList([1, 2])","Uint8List.fromList([1, 2]).asUnmodifiableView()","Float64List(0).cast<int>()","const [1, 2].cast<int>()","[1, 2].cast<int>()","<int>[].cast<int>()","[1, 2].asMap().values.toList(growable: false)","'ab'.codeUnits","''.codeUnits","<int>[]","[1, 2]","[1, 2].reversed.toList(growable: false)","[...[1, 2]]"]
ML=["length = r.length","length = 0","length = -1","add(1)","addAll([])","addAll(const [])","addAll([3])","addAll(l([]))","insert(0, 1)","insertAll(0, [])","insertAll(9, [])","insertAll(0, l([]))","remove(99)","remove(null)","removeAt(0)","removeAt(-1)","removeLast()","removeWhere(c)","removeWhere((e) => false)","retainWhere(c)","retainWhere((e) => true)","removeRange(0, 0)","removeRange(1, 0)","removeRange(0, 9)","replaceRange(0, 0, [])","replaceRange(0, 0, [9])","replaceRange(0, r.length, r.toList())","replaceRange(5, 4, [])","setRange(0, 0, [])","setRange(0, 0, [], 9)","setRange(0, 0, [], -1)","setRange(0, 9, [])","setRange(1, 0, [])","setRange(0, 0, l([]))","setRange(0, r.length, r)","setAll(0, [])","setAll(9, [])","setAll(-1, [])","setAll(0, l([]))","fillRange(0, 0, 1)","fillRange(0, 0)","fillRange(0, 9)","fillRange(1, 0, 1)","sort()","sort(z)","shuffle()","clear()","first = 1","last = 1","[0] = 1","[9] = 1","[-1] = 1"]
RS=["const <int>{}","const {1, 2}","Set<int>.unmodifiable(<int>{})","Set.unmodifiable({1, 2})","UnmodifiableSetView(<int>{})","UnmodifiableSetView({1, 2})","<int>{}","{1, 2}","{1: 1}.keys.toSet()","const {1, 2}.cast<int>()","const {1, 2}.toSet()","const {1, 2}.union({})"]
MS=["add(1)","add(9)","addAll([])","addAll({1})","addAll(l([]))","remove(99)","remove(1)","remove(null)","removeAll([])","removeAll([99])","removeAll(l([]))","retainAll([1, 2])","retainAll([])","removeWhere(c)","removeWhere((e) => false)","retainWhere(c)","retainWhere((e) => true)","clear()"]
RM=["const <String, int>{}","const {'a': 1}","Map<String, int>.unmodifiable({})","Map.unmodifiable({'a': 1})","UnmodifiableMapView(<String, int>{})","UnmodifiableMapView({'a': 1})","<String, int>{}","{'a': 1}","const {'a': 1}.cast<String, int>()","['x'].asMap().map((k, v) => MapEntry(v, k))","Map.of(const {'a': 1})"]
MM=["['a'] = 1","['z'] = 1","addAll({})","addAll({'a': 1})","addEntries([])","addEntries(l([]))","addEntries([MapEntry('a', 1)])","putIfAbsent('a', n)","putIfAbsent('z', n)","update('a', u)","update('z', u)","update('z', u, ifAbsent: n)","update('a', u, ifAbsent: n)","updateAll(v)","remove('a')","remove('z')","remove(null)","removeWhere(w)","removeWhere((k, v) => false)","clear()"]
RQ=["Queue<int>()","ListQueue<int>()","DoubleLinkedQueue<int>()","Queue.of([1, 2])","DoubleLinkedQueue.of([1, 2])"]
MQ=["removeFirst()","removeLast()","remove(9)","addAll([])","removeWhere(c)","retainWhere(c)","clear()","first","last","single","elementAt(0)","elementAt(-1)"]
RA=["[10, 20].asMap()","<int>[].asMap()","const [10].asMap()"]
MA=["[0]","[9]","[-1]","[0] = 1","containsKey(0)","containsKey(9)","containsKey(-1)","containsValue(10)","addAll({})","remove(0)","clear()","update(0, (x) => x)","updateAll((k, v) => v)","removeWhere((k, v) => false)","putIfAbsent(0, () => 1)","putIfAbsent(9, () => 1)","keys","values","entries.length"]
C="""import 'dart:collection'; import 'dart:typed_data';
final b = StringBuffer();
bool c(int e) { b.write('c$e '); return false; } int z(int x, int y) { b.write('z '); return x - y; } int n() { b.write('n '); return 5; } int u(int x) { b.write('u$x '); return x; } int v(String k, int x) { b.write('v$k '); return x; } bool w(String k, int x) { b.write('w$k '); return false; }
Iterable<X> l<X>(List<X> x) sync* { b.write('l '); yield* x; }
void t(String n, Object? Function() f) { b.clear(); String o; try { final x = f(); o = '$x'; } catch (e) { final k = e is RangeError ? 'RangeError' : e is ArgumentError ? 'ArgumentError' : e is StateError ? 'StateError' : e is ConcurrentModificationError ? 'CME' : e is UnsupportedError ? 'Unsupported' : e is TypeError ? 'TypeError' : '?'; o = '!$k ${e is TypeError || k == '?' ? '' : '$e'.split('\\n').first}'; } print('$n => $o  | $b'); }
"""
out=[C];calls=[];k=n=0
for st,rs,ms in (('List<int>',RL,ML),('Set<int>',RS,MS),('Map<String, int>',RM,MM),('Queue<int>',RQ,MQ),('Map<int, int>',RA,MA)):
    for x in rs:
        L=[]
        for m in ms:
            e='r'+('' if m[0]=='[' else '.')+m
            void=m.startswith(('add(1','addAll','insert','removeWhere','retainWhere','removeRange','replaceRange','setRange','setAll','fillRange','sort','shuffle','clear','removeAll','retainAll','addEntries','updateAll')) and not (st[0]=='S' and m.startswith('add('))
            lab=(st[0]+st[3]+' '+x+' '+m).replace("'",'`').replace('$','\\$')
            L.append(f"  t('{lab}', () {{ final {st} r = {x}; try {{ "+(f"{e}; return 'void';" if void else f"final Object? q = {e}; return q;")+" } finally { b.write('$r'); } });"); n+=1
        out.append(f"void g{k}() {{\n"+'\n'.join(L)+"\n}"); calls.append(f"g{k}();"); k+=1
out.append("void main() { "+' '.join(calls)+" }"); open('t/H82.dart','w').write('\n'.join(out)+'\n'); print(n)
