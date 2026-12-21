// Helper library of c12: a mixin (no `on` clause) that overrides, with
// getters only, fields declared by the class it is applied to.

int hits = 0;

mixin OverrideGetters {
  int get plain {
    hits++;
    return 42;
  }

  int get lateCount => 43;
  List<int> get items => const [1, 2, 3];
  List<int>? get maybe => const [4];
}
