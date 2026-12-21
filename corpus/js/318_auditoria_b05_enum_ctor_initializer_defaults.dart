// Attacks: eager enum values (219d5614). Values written without arguments
// (`a`, not `a()`) but whose unnamed constructor has an initializer list and
// optional parameters with constant defaults referring to a class and an enum
// declared later, plus an assert. The eager path only checks
// `arguments.is_none()` and an empty constructor name.

enum Mode {
  first,
  second,
  third(Later(9));

  const Mode([this.later = const Later(1)])
      : kind = Flavor.sweet,
        tags = const [Flavor.sour],
        assert(Flavor.sweet != Flavor.sour);

  final Later later;
  final Flavor kind;
  final List<Flavor> tags;
}

class Later {
  final int n;
  const Later(this.n);
}

enum Flavor { sweet, sour }

void main() {
  for (final m in Mode.values) {
    print('${m.name} ${m.later.n} ${m.kind.name} ${m.tags.first.name}');
  }
  print(identical(Mode.first.later, Mode.second.later));
  print(identical(Mode.first.later, const Later(1)));
  print(identical(Mode.first.kind, Flavor.sweet));
}
