// Annotations that create with a constructor that a mixin application forwards,
// with an extension type and through an alias: valid programs, in every place of
// an annotation.
abstract class Rule {
  const Rule([this.level = 0]);
  const Rule.named(this.level);
  final int level;
}

mixin Checked {}
mixin Logged {
  static int get count => 0;
  int get twice => 2;
}

class Strict = Rule with Checked;
class Stricter = Strict with Logged;
class Typed<T> = Rule with Checked;

extension type const Mark(int value) {}
extension type const Pair<T>.of(T value) {}

typedef Short = Strict;
typedef Of<T> = Typed<T>;
typedef OfInt = Typed<int>;

@Strict()
@Strict(1)
@Strict.named(2)
@Strict.new(3)
@Stricter()
@Typed<int>()
@Typed<String>.named(4)
@Typed(5)
class Item<@Strict() T> {
  @Short(1)
  @Stricter.named(2)
  final int size;

  @OfInt()
  Item(@Of<int>(1) this.size);

  @Of(2)
  int area(@Mark(1) int other) => size * other;
}

@Mark(1)
@Mark.new(2)
@Pair<int>.of(1)
@Pair.of('a')
enum Kind {
  @Strict()
  one,
  @Kind.one
  two,
}

@Strict.named(7)
extension Twice on int {
  @Stricter(8)
  int get twice => this * 2;
}

@Short.named(1)
int run() {
  @Strict()
  var total = 0;
  @Typed<int>()
  void add(@Strict() int n) => total += n;
  add(Item<int>(3).area(4));
  add(5.twice);
  return total;
}

void main() {
  print(run());
  print(Kind.values.length);
  const rule = Strict(4);
  print(rule.level);
  print(identical(const Stricter(1), const Stricter(1)));
  print(const Typed<int>.named(6).level);
}
