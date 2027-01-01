import 'dart:ffi';

// A struct or union passed by value whose last use is the argument itself: its bytes are
// read by the call, so they live until the call has copied them.
final class Pair extends Struct {
  @Int64()
  external int a;
  @Int64()
  external int b;
}

final class Big extends Struct {
  @Array(6)
  external Array<Int64> items;
}

final class Word extends Union {
  @Int64()
  external int whole;
  @Double()
  external double real;
}

Pair pair(int a) => Struct.create<Pair>()
  ..a = a
  ..b = a + 1;

Big big(int a) {
  final b = Struct.create<Big>();
  for (var i = 0; i < 6; i++) {
    b.items[i] = a + i;
  }
  return b;
}

Word word(int a) => Union.create<Word>()..whole = a;

List<Object?> junk = [];
int sumPair(Pair p, Pair q) {
  junk = [for (var i = 0; i < 20; i++) pair(-1)];
  return p.a + p.b + q.a + q.b;
}

int sumBig(Big b) {
  junk = [for (var i = 0; i < 20; i++) big(-1)];
  var s = 0;
  for (var i = 0; i < 6; i++) {
    s += b.items[i];
  }
  return s;
}

int ofWord(Word w, int n) => w.whole + n;

Pair swap(Pair p) => pair(p.b);

typedef SumPair = Int64 Function(Pair, Pair);
typedef SumBig = Int64 Function(Big);
typedef OfWord = Int64 Function(Word, Int64);
typedef Swap = Pair Function(Pair);

void main() {
  final ofPair = Pointer.fromFunction<SumPair>(
    sumPair,
    0,
  ).asFunction<int Function(Pair, Pair)>();
  final ofBig = Pointer.fromFunction<SumBig>(
    sumBig,
    0,
  ).asFunction<int Function(Big)>();
  final ofUnion = Pointer.fromFunction<OfWord>(
    ofWord,
    0,
  ).asFunction<int Function(Word, int)>();
  final swapped = Pointer.fromFunction<Swap>(
    swap,
  ).asFunction<Pair Function(Pair)>();

  var wrong = 0;
  for (var i = 0; i < 2000; i++) {
    if (ofPair(pair(i), pair(2 * i)) != 6 * i + 2) wrong++;
    if (ofBig(big(i)) != 6 * i + 15) wrong++;
    if (ofUnion(word(i), i) != 2 * i) wrong++;
    final same = pair(i);
    if (ofPair(same, same) != 4 * i + 2) wrong++;
    // The result of one call is the argument of the next.
    if (swapped(swapped(pair(i))).a != i + 2) wrong++;
  }
  print('wrong: $wrong');
  print('${ofPair(pair(1), pair(10))} ${ofBig(big(1))} ${ofUnion(word(5), 1)}');
  print('${swapped(pair(7)).a} ${swapped(pair(7)).b} ${junk.length}');
}
