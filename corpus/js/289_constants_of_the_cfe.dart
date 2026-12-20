// Constants that the CFE evaluates and the analyzer refuses, and the
// representation that an extension type has from one it implements.
enum Plain { a, b }

extension type const Id(int raw) {
  int get twice => raw * 2;
}

extension type const UserId(Id id) implements Id {
  int get next => raw + 1;
}

extension type const Box<T>(T content) {}

extension type const ListBox<E>(List<E> items) implements Box<List<E>> {}

typedef Alias = Id;

const int? some = 3;
const String? none = null;

class Holder {
  final int size;
  final int? length;
  const Holder(int? size, String? text)
      : size = size!,
        length = text?.length;
}

void main() {
  const values = Plain.values;
  const raw = Id(4).raw + 1;
  const inherited = UserId(Id(5)).raw;
  const nothing = none?.length ?? -1;
  const sure = some!;
  const aliased = Alias(6);
  const holder = Holder(2, null);
  print('$values $raw $inherited $nothing $sure ${aliased.raw}');
  print('${holder.size} ${holder.length}');
  const make = Id.new;
  print(make(8).raw);

  final user = UserId(Id(10));
  final int plain = user.raw;
  print('$plain ${user.twice} ${user.next} ${user.raw.isEven}');
  final box = ListBox<int>([1, 2]);
  print('${box.content.length} ${box.content.first.isOdd} ${box.items}');
}
