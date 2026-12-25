// Annotations that the front end accepts: valid creations through an alias, of
// an extension type, of a mixin application and with inferred type arguments,
// and the ones it does not evaluate, in the parameters of a function type and
// on a pattern declaration.
class Positive {
  final int value;
  const Positive(this.value) : assert(value > 0);
}

class Of<T> {
  final T value;
  const Of(this.value) : assert(value is! List<String>);
}

extension type const Id(int value) {
  const Id.after(int before) : value = before + 1;
}

mixin Mark {}
class Marked = Positive with Mark;
typedef Alias = Positive;
typedef IdAlias = Id;
typedef OfList<T> = Of<List<T>>;

@Alias(1)
@IdAlias(1)
@IdAlias.after(1)
@Marked(2)
@OfList([1])
@OfList<int>([1])
@Of(1)
@Of<Object>('x')
class Everything<@Positive(1) T> {}

typedef Callback = void Function(@Positive(0) int x);
typedef void OldCallback(@Positive(0) int x);
void Function<@Positive(0) T>()? generic;
void takes(void callback(@Positive(0) int x)) => callback(1);

void main() {
  @Positive(0)
  final (a, b) = (1, 2);
  takes((x) => print([a, b, x]));
  print([generic, Everything<int>().runtimeType]);
}
