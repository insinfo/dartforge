// Objects with a state of their own in a message to the same isolate: queues,
// sorted and linked collections, builders, iterators, views, a closure. What the
// original does after it was sent does not show in the copy, nor the other way
// around (N229).
import 'dart:collection';
import 'dart:convert';
import 'dart:isolate';
import 'dart:math';
import 'dart:typed_data';

final class Node extends LinkedListEntry<Node> {
  int n;
  Node(this.n);
  String toString() => 'n$n';
}

class Holder {
  final StringBuffer inner = StringBuffer('in');
  final List<StringBuffer> many = [StringBuffer('a'), StringBuffer()];
  late final Map<String, StringBuffer> byName = {'x': StringBuffer('x')};
}

class Sink2 implements StringSink {
  final b = StringBuffer();
  void write(Object? o) => b.write(o);
  void writeAll(Iterable o, [String s = '']) => b.writeAll(o, s);
  void writeCharCode(int c) => b.writeCharCode(c);
  void writeln([Object? o = '']) => b.writeln(o);
  String toString() => b.toString();
}

Future<Object?> copy(Object? o) async {
  final p = ReceivePort();
  p.sendPort.send(o);
  final r = await p.first;
  return r;
}

Future<void> main() async {
  final q = Queue<int>.of([1, 2, 3]);
  final dq = DoubleLinkedQueue<int>.of([1, 2, 3]);
  final tree = SplayTreeMap<int, String>.of({2: 'b', 1: 'a'});
  final treeSet = SplayTreeSet<int>.of([3, 1]);
  final list = LinkedList<Node>()..addAll([Node(1), Node(2)]);
  final holder = Holder()..byName['x']!.write('1');
  final sink = Sink2()..write('s');
  final bytes = BytesBuilder()..add([1, 2]);
  final bytes2 = BytesBuilder(copy: false)..add(Uint8List.fromList([1, 2]));
  final bytes3 = BytesBuilder();
  final data = ByteData(4);
  final view = Uint8List.sublistView(data, 1, 3);
  final growable = <int>[1, 2];
  final it = growable.iterator..moveNext();
  final chars = 'héllo'.runes.iterator..moveNext();
  final text = 'a😀b'.runes.iterator..moveNext();
  final qi = q.iterator..moveNext();
  final ti = tree.keys.iterator..moveNext();
  final random = Random(7)..nextInt(100);
  final watch = Stopwatch();
  final cast = growable.cast<num>();
  final un = UnmodifiableListView(growable);
  final exp = RegExp('(a)(b)').allMatches('abab').iterator..moveNext();
  final jb = JsonUtf8Encoder();
  final clos = () {
    growable.add(growable.length + 1);
    return growable.length;
  };
  final all = [
    q,
    dq,
    tree,
    treeSet,
    list,
    holder,
    sink,
    bytes,
    bytes2,
    bytes3,
    data,
    view,
    growable,
    it,
    chars,
    text,
    qi,
    ti,
    random,
    watch,
    cast,
    un,
    exp,
    jb,
    clos
  ];
  final c = await copy(all) as List;
  // The originals change.
  q
    ..addLast(4)
    ..removeFirst();
  dq
    ..addLast(4)
    ..removeFirst();
  tree[0] = 'z';
  treeSet.add(9);
  list.first.n = 50;
  list.add(Node(3));
  holder.inner.write(' more of the original');
  holder.many[0].write('original');
  holder.many[1].write('original');
  holder.byName['x']!.write('original');
  sink.write('original');
  bytes.add([3, 4]);
  bytes2.add([3, 4]);
  bytes3.add([3, 4]);
  data.setUint8(1, 77);
  clos();
  while (chars.moveNext()) {}
  while (text.moveNext()) {}
  random.nextInt(100);
  show('copy', c);
  show('original', all);
}

void show(String title, List c) {
  final [
    q as Queue<int>,
    dq as DoubleLinkedQueue<int>,
    tree as SplayTreeMap,
    treeSet as SplayTreeSet,
    list as LinkedList<Node>,
    holder as Holder,
    sink as Sink2,
    bytes as BytesBuilder,
    bytes2 as BytesBuilder,
    bytes3 as BytesBuilder,
    data as ByteData,
    view as Uint8List,
    growable as List<int>,
    it as Iterator,
    chars as RuneIterator,
    text as RuneIterator,
    qi as Iterator,
    ti as Iterator,
    random as Random,
    watch as Stopwatch,
    cast as List<num>,
    un as List<int>,
    exp as Iterator<RegExpMatch>,
    jb as JsonUtf8Encoder,
    clos as int Function()
  ] = c;
  print('$title:');
  print([q, dq, tree, treeSet, list]);
  holder.inner.write('|w');
  print([holder.inner, holder.many, holder.byName, sink]);
  print([bytes.toBytes(), bytes2.toBytes(), bytes3.toBytes()]);
  data.setUint8(2, 5);
  print([view, data.getUint8(1)]);
  print([growable, cast, un, clos(), growable.length, cast.length, un.length]);
  print([chars.current, chars.rawIndex, text.current, text.rawIndex]);
  Object? step(Iterator i) {
    try {
      return i.moveNext() ? i.current : 'end';
    } catch (e) {
      return e.runtimeType;
    }
  }

  print([
    step(it),
    step(qi),
    step(ti),
    exp.current[0],
    exp.moveNext(),
    exp.moveNext()
  ]);
  print([
    random.nextInt(1000),
    random.nextInt(1000),
    watch.isRunning,
    jb.convert([1])
  ]);
}
