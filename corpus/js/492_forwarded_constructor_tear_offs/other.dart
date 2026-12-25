/// The library that declares part of the superclasses and of the applications.
library;

int created = 0;

class Shape<T> {
  final T side;
  final int count;
  final List<T> more;
  Shape(this.side, [this.count = 7]) : more = [side] {
    created++;
    print('Shape $runtimeType $side $count ${more is List<String>}');
  }
  Shape.named(this.side, {this.count = 3, List<T>? more})
      : more = more ?? <T>[] {
    created++;
    print('Shape.named $runtimeType $side $count ${this.more is List<String>}');
  }
  Shape._hidden(this.side)
      : count = -1,
        more = const [];
  factory Shape.made(T side) => Shape(side);
}

mixin Marked {
  final String mark = 'mark ${created + 100}';
}

class Far<T> = Shape<T> with Marked;
class FarText = Shape<String> with Marked;

Object hidden() => (FarText._hidden)('h');
Object hiddenGeneric() => (Far<int>._hidden)(1);
bool sameHidden() => FarText._hidden == FarText._hidden;
