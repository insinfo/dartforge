# H81: methods of the core library x receivers x arguments; the value, the state of the receiver afterwards, the type and text of the error
R={'List':["<int>[]","[3, 1, 2]","List.filled(3, 1)","List.filled(0, 0)","const [1, 2, 3]","List.unmodifiable([1, 2])","List.generate(4, (i) => i, growable: false)","Uint8List.fromList([1, 2, 255])","Int32List(2)","UnmodifiableListView([1, 2])","[1, 2, 3].sublist(1)","[5, 6].toList(growable: false)"],
'Set':["<int>{}","{3, 1, 2}","const {1, 2}","HashSet.of([2, 1])","SplayTreeSet.of([3, 1, 2])","Set.unmodifiable([1])","UnmodifiableSetView({1, 2})","<int>{}..addAll([1, 2])","Set<int>.identity()..add(1)"],
'Map':["<String, int>{}","{'a': 1, 'b': 2}","const {'a': 1}","HashMap.of({'a': 1})","SplayTreeMap.of({'b': 2, 'a': 1})","Map.unmodifiable({'a': 1})","UnmodifiableMapView({'a': 1})","Map<String, int>.identity()..['a'] = 1"],
'Queue':["Queue<int>()","Queue.of([1, 2, 3])","ListQueue<int>.of([1, 2])","DoubleLinkedQueue<int>.of([1, 2])"],
'Iterable':["const Iterable<int>.empty()","[1, 2, 3].map((e) => e + 1)","[1, 2, 3].where((e) => e > 1)","Iterable.generate(3, (i) => i)","[1, 2, 3].skip(1)","[1, 2, 3].take(2)","[1, 2, 3].reversed","{1: 2}.keys","{1: 2}.values","[1, 2].followedBy([3])","[1, 2, 3].expand((e) => [e, e])","[1, 2].cast<num>().cast<int>()","[1, 2, 3].skipWhile((e) => e < 2)","[1, 2, 3].takeWhile((e) => e < 3)","(() sync* { yield 1; yield 2; })()"],
'String':["''","'abc'","' a\\tb '","'a-b-c'","'\\u{1F600}x'","'ABCß'","'123'"],
'int':["0","1","-5","255","9007199254740991","-1"],
'double':["0.0","-0.0","1.5","-2.5","double.nan","double.infinity","1e21","1e-7","123456789.125","2.0"]}
IT="length;isEmpty;isNotEmpty;first;last;single;toList();toList(growable: false);toSet().length;join('-');join();contains(1);contains(null);elementAt(0);elementAt(1);elementAt(-1);elementAt(9);elementAtOrNull(9);firstOrNull;lastOrNull;singleOrNull;firstWhere((e) => e > 9);firstWhere((e) => e > 9, orElse: () => 7);lastWhere((e) => e > 9);lastWhere((e) => e < 9);singleWhere((e) => e > 0);singleWhere((e) => e == 1);any((e) => e > 1);every((e) => e > 0);reduce((a, b) => a + b);fold<int>(0, (a, b) => a + b);take(2);take(-1);skip(1);skip(-1);skip(9).first;expand((e) => [e]).length;followedBy([9]);map((e) => e * 2);where((e) => e > 1);whereType<String>();cast<int>().first;cast<String>().toList();indexed.first;iterator.moveNext();(r.iterator..moveNext()).current;toString();forEach((e) => b.write(e))"
M={'Iterable':IT,
'List':IT+";[0];[1];[-1];[9];[0] = 9;[9] = 9;[-1] = 0;length = 1;length = 5;length = -1;length = 0;add(7);addAll([7, 8]);addAll(r);insert(0, 7);insert(3, 7);insert(9, 7);insert(-1, 7);insertAll(1, [7, 8]);insertAll(9, [7]);insertAll(0, r);remove(1);remove(99);removeAt(0);removeAt(9);removeAt(-1);removeLast();removeRange(0, 1);removeRange(1, 0);removeRange(0, 9);removeWhere((e) => e > 1);retainWhere((e) => e > 1);clear();sort();sort((a, b) => b - a);reversed.toList();sublist(1);sublist(1, 2);sublist(9);sublist(2, 1);sublist(0, 9);getRange(0, 1);getRange(0, 9);getRange(1, 0);setRange(0, 1, [9]);setRange(0, 2, [9]);setRange(1, 2, r);setRange(0, 1, [9], -1);setRange(0, 1, [9], 5);setAll(0, [9]);setAll(1, [9, 9, 9, 9, 9]);setAll(-1, [9]);fillRange(0, 1, 9);fillRange(0, 9, 9);fillRange(0, 1);replaceRange(0, 1, [8, 9]);replaceRange(0, 9, []);replaceRange(1, 0, []);indexOf(1);indexOf(1, 9);indexOf(1, -1);lastIndexOf(1);lastIndexOf(1, -1);indexWhere((e) => e > 1);lastIndexWhere((e) => e > 1);asMap();asMap()[9]; + [5];first = 5;last = 5;shuffle(Random(1));forEach((e) { r.add(e); if (r.length > 9) throw 'stop'; });map((e) { r.clear(); return e; }).toList();forEach((e) => r.remove(e));singleWhere((e) => e > 9, orElse: () => 5)",
'Set':IT+";add(1);add(9);addAll([1, 9]);remove(1);remove(9);removeAll([1, null]);retainAll([1]);removeWhere((e) => e > 1);retainWhere((e) => e > 1);clear();lookup(1);lookup(9);lookup(null);containsAll([1]);union({9});intersection({1});difference({1});forEach((e) { if (r.length > 9) throw 'stop'; r.add(e + 1); });forEach((e) => r.remove(e));map((e) { if (r.length > 9) throw 'stop'; r.add(e + 10); return e; }).toList()",
'Queue':IT+";add(9);addFirst(9);addLast(9);addAll([8, 9]);removeFirst();removeLast();remove(1);remove(9);removeWhere((e) => e > 1);retainWhere((e) => e > 1);clear();forEach((e) { if (r.length > 9) throw 'stop'; r.add(e); })",
'Map':"length;isEmpty;isNotEmpty;keys;values;entries.length;entries.first.key;['a'];['z'];[null];[1];['a'] = 9;['z'] = 9;containsKey('a');containsKey(null);containsValue(1);putIfAbsent('a', () => 5);putIfAbsent('z', () => 5);update('a', (v) => v + 1);update('z', (v) => v);update('z', (v) => v, ifAbsent: () => 4);updateAll((k, v) => v * 2);remove('a');remove('z');remove(1);removeWhere((k, v) => v > 1);clear();addAll({'q': 1});addAll(r);addEntries([MapEntry('w', 2)]);map((k, v) => MapEntry(v, k));forEach((k, v) => b.write('$k$v'));forEach((k, v) => r.remove(k));forEach((k, v) { if (r.length > 9) throw 'stop'; r['$k$k'] = 1; });cast<Object, num>().length;cast<int, int>().keys.first;toString();putIfAbsent('y', () { r['y'] = 3; return 4; });putIfAbsent('y', () => throw 'x');keys.first;values.last;keys.map((k) { if (r.length > 9) throw 'stop'; r['n$k'] = 1; return k; }).toList();entries.map((e) => '$e').join()",
'String':"length;isEmpty;[0];[9];[-1];codeUnitAt(0);codeUnitAt(9);codeUnits;runes;runes.last;toUpperCase();toLowerCase();trim();trimLeft();trimRight();substring(1);substring(1, 2);substring(2, 1);substring(9);substring(-1);substring(0, 9);indexOf('b');indexOf('b', 9);indexOf('b', -1);indexOf('');lastIndexOf('b');lastIndexOf('b', 0);lastIndexOf('b', -1);lastIndexOf('b', 9);contains('b');contains('b', 9);contains(RegExp('B', caseSensitive: false));startsWith('a');startsWith('b', 1);startsWith('b', 9);startsWith(RegExp('b'), 1);endsWith('c');split('-');split('');split(RegExp('-'));split(RegExp('(b)'));replaceAll('b', r'$&');replaceAll(RegExp('(b)'), r'$1');replaceAll('', '-');replaceFirst('b', 'X');replaceFirst('b', 'X', 9);replaceFirst('b', 'X', 2);replaceRange(0, 1, 'Q');replaceRange(1, null, 'Q');replaceRange(2, 1, 'Q');replaceRange(0, 9, 'Q');replaceAllMapped(RegExp('.'), (m) => '<${m[0]}>');replaceFirstMapped('b', (m) => '${m.start}${m.end}');splitMapJoin(RegExp('b'), onMatch: (m) => '[${m[0]}]', onNonMatch: (s) => '($s)');padLeft(6);padRight(6, '.');padLeft(6, 'xy');padLeft(-1); * 2; * 0; * -1;compareTo('b');allMatches('abcabc').length;allMatches('abc', 9).length;matchAsPrefix('abc', 9);matchAsPrefix('abc')?.end; + 'z';hashCode == r.hashCode;runtimeType",
'int':"toString();toRadixString(16);toRadixString(1);toRadixString(37);toStringAsFixed(2);toStringAsFixed(-1);toStringAsFixed(21);toStringAsExponential();toStringAsExponential(3);toStringAsPrecision(3);toStringAsPrecision(0);toStringAsPrecision(22);abs();sign;isEven;isOdd;isNegative;isFinite;bitLength;toDouble();round();ceil();gcd(6);gcd(0);modInverse(7);modInverse(0);modPow(3, 7);modPow(-1, 7);modPow(3, 0);pow0;clamp(1, 3);clamp(3, 1);compareTo(2);compareTo(double.nan);remainder(3);remainder(0); ~/ 2; ~/ 0; % 3; % 0; % -3; / 0; / 2; << 2; << 40; << -1; >> 1; >> 70; >> -1; >>> 1; >>> 40; >>> -1; & 6; | 6; ^ 6; == 1.0;toSigned(4);toUnsigned(4);toUnsigned(8);toSigned(0);hashCode == r.hashCode; + 0.5; * -1; - 1",
'double':"toString();toInt();round();floor();ceil();truncate();roundToDouble();floorToDouble();ceilToDouble();truncateToDouble();toStringAsFixed(0);toStringAsFixed(2);toStringAsFixed(20);toStringAsFixed(21);toStringAsExponential();toStringAsExponential(2);toStringAsExponential(21);toStringAsPrecision(2);toStringAsPrecision(21);toStringAsPrecision(0);abs();sign;isNaN;isNegative;isInfinite;isFinite;clamp(-1, 1);clamp(1, -1);clamp(double.nan, 1);compareTo(0.0);compareTo(double.nan);remainder(1);remainder(0); ~/ 1; ~/ 0; % 1; % 0; % -2; / 0; == 0; == r;hashCode == r.hashCode; < 0; > double.nan; * 0; + 1"}
M['int']=M['int'].replace('pow0;','')
C="""import 'dart:collection'; import 'dart:math'; import 'dart:typed_data';
final b = StringBuffer();
String s(Object? x) => x is String ? '"$x"' : x is double && x is! int ? '$x' : x is Iterable && x is! List && x is! Set && x is! Queue ? '($x)' : '$x';
void t(String n, String state, Object? Function() f) { b.clear(); String o; try { o = s(f()); } catch (e) { final k = e is RangeError ? 'RangeError' : e is ArgumentError ? 'ArgumentError' : e is StateError ? 'StateError' : e is ConcurrentModificationError ? 'CME' : e is UnsupportedError ? 'Unsupported' : e is TypeError ? 'TypeError' : e is NoSuchMethodError ? 'NSM' : e is FormatException ? 'Format' : e is StackOverflowError ? 'SO' : '?'; o = '!$k ${e is TypeError || k == '?' ? '' : '$e'.split('\\n').first}'; } print('$n => $o $b'); }
"""
def cut(x):
    d=0; c=''; r=[]
    for ch in x:
        if ch in '([{': d+=1
        elif ch in ')]}': d-=1
        if ch==';' and d==0: r.append(c); c=''
        else: c+=ch
    return r+[c]
out=[C];calls=[];n=0;k=0
VOID=('forEach','insert(','insertAll','removeRange','removeWhere','retainWhere','clear()','sort','setRange','setAll','fillRange','replaceRange(','addAll','addEntries','updateAll','shuffle','removeAll','retainAll','addFirst','addLast')
for ty,rs in R.items():
    for x in rs:
        body=[]
        for m in cut(M[ty]):
            if not m: continue
            if m.startswith('(r.iterator'): e=m
            elif m[0] in '[ ': e='r'+m
            else: e='r.'+m
            if e.endswith(('..length',)) : pass
            isv=(m.startswith(VOID) and not (ty=='String')) or (m.startswith('add(') and ty in('List','Queue'))
            if m.startswith('removeRange') and ty=='String': isv=False
            lab=(ty+' '+x+' '+m).replace('\\','\\\\').replace("'",'`').replace('$','\\$')
            st={'List':'List<int>','Set':'Set<int>','Map':'Map<String, int>','Queue':'Queue<int>','Iterable':'Iterable<int>','String':'String','int':'int','double':'double'}[ty]
            shown = ty in ('List','Set','Map','Queue')
            f=f"() {{ final {st} r = {x}; try {{ "+(f"{e}; return 'void';" if isv else f"final Object? v = {e}; return v is Iterable || v is Map ? '$v' : v;")+" } finally { "+("b.write(' | $r');" if shown else '')+" } }"
            body.append(f"  t('{lab}', '', {f});"); n+=1
        out.append(f"void g{k}() {{\n"+'\n'.join(body)+"\n}"); calls.append(f"g{k}();"); k+=1
out.append("void main() { "+' '.join(calls)+" }")
open('t/H81.dart','w').write('\n'.join(out)+'\n'); print(n)
