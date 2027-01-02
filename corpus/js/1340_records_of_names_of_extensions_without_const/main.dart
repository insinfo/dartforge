// The static members of an extension and the constructors of an extension type, also the
// one that its declaration writes, are constants like those of a class: a record of them
// without `const` is one object.
import 'lib.dart';
import 'lib.dart' as p;

const extF = Ext.f;
const genNew = Gen<int>.new;
const genBare = Gen.new;
const extSame = Ext.same;

void main() {
  final forms = <String, Object? Function()>{
    'Ext.f': () => Ext.f,
    'Ext.same<int>': () => Ext.same<int>,
    'Gen.s': () => Gen.s,
    'Gen.same<int>': () => Gen.same<int>,
    'Id.s': () => Id.s,
    'Id.new': () => Id.new,
    'Id.named': () => Id.named,
    'Id': () => Id,
    'Gen': () => Gen,
    'Gen<int>': () => Gen<int>,
    'Gen.new': () => Gen.new,
    'Gen<int>.new': () => Gen<int>.new,
    'Gen.two': () => Gen.two,
    'Gen<int>.two': () => Gen<int>.two,
    'Gen<int>.make': () => Gen<int>.make,
    'Named.wrap': () => Named.wrap,
    'Named<int>.wrap': () => Named<int>.wrap,
    'C.same<int>': () => C.same<int>,
    'C<int>.red': () => C<int>.red,
    'App.named': () => App.named,
    'App<int>.named': () => App<int>.named,
    'App<int>.new': () => App<int>.new,
    'AG.new': () => AG.new,
    'AG<int>.new': () => AG<int>.new,
    'AI.new': () => AI.new,
    'AC.named': () => AC.named,
    'p.Ext.f': () => p.Ext.f,
    'p.Gen<int>.new': () => p.Gen<int>.new,
    'p.C<int>.named': () => p.C<int>.named,
    'rec Ext.f': () => (Ext.f, Id),
    'rec Ext.same<int>': () => (Ext.same<int>, Id),
    'rec Gen.s': () => (Gen.s, Id),
    'rec Gen.same<int>': () => (Gen.same<int>, Id),
    'rec Id.s': () => (Id.s, Id),
    'rec Id.new': () => (Id.new, Id.s),
    'rec Id.named': () => (Id.named, Id.s),
    'rec Gen': () => (Gen, Id),
    'rec Gen<int>': () => (Gen<int>, Id),
    'rec Gen.new': () => (Gen.new, Id),
    'rec Gen<int>.new': () => (Gen<int>.new, Id),
    'rec Gen.two': () => (Gen.two, Id),
    'rec Gen<int>.two': () => (Gen<int>.two, Id),
    'rec Gen<int>.make': () => (Gen<int>.make, Id),
    'rec Named.wrap': () => (Named.wrap, Id),
    'rec Named<int>.wrap': () => (Named<int>.wrap, Id),
    'rec C.same<int>': () => (C.same<int>, Id),
    'rec C<int>.red': () => (C<int>.red, Id),
    'rec App.named': () => (App.named, Id),
    'rec App<int>.named': () => (App<int>.named, Id),
    'rec App<int>.new': () => (App<int>.new, Id),
    'rec AG.new': () => (AG.new, Id),
    'rec AG<int>.new': () => (AG<int>.new, Id),
    'rec AI.new': () => (AI.new, Id),
    'rec AC.named': () => (AC.named, Id),
    'rec p.Ext.f': () => (p.Ext.f, Id),
    'rec p.Ext.e': () => (p.Ext.e, Id),
    'rec p.Gen<int>.new': () => (p.Gen<int>.new, Id),
    'rec p.C<int>.named': () => (p.C<int>.named, Id),
    'rec p.Gen<int>': () => (p.Gen<int>, Id),
    'const rec': () => const (Ext.f, Gen<int>.new, Gen, Gen<int>),
    'inside an extension': () => 1.pairs,
    'inside an unnamed extension': unnamed,
    'its constant': unnamedConstant,
    'text': () => 'v=${Ext.e}',
    'instantiated by the context': () {
      final (int Function(int), Object) r = (Ext.same, Id);
      return r;
    },
    'instantiated constructor': () {
      final (Gen<int> Function(int), Object) r = (Gen.new, Id);
      return r;
    },
    'nested': () => ((Ext.f, Id), (Gen<int>.new, Id)),
  };
  forms.forEach((name, make) {
    final one = make(), other = make();
    print('$name: ${identical(one, other)} ${one == other}');
  });
  print([
    identical(Ext.f, extF),
    identical(Gen<int>.new, genNew),
    identical(Gen.new, genBare),
    identical((Ext.f, Id), (Ext.f, Id)),
    identical((Ext.f, Ext.e), const (extF, Ext.e)),
    identical((Gen<int>.new, Ext.e), const (genNew, Ext.e)),
    identical((Gen<int>.new, Id), (Gen<num>.new, Id)),
    identical((Gen<int>, Id), (Gen<num>, Id)),
    identical((Ext.f, Id), (p.Ext.f, Id)),
  ]);
  print([
    identical(const [Ext.f], const [extF]),
    identical(const [Ext.f], const [Ext.f]),
    identical(const [Gen<int>.new], const [genNew]),
    identical(const [Gen<int>.new], const [Gen<int>.new]),
    identical(const [Gen<int>], const [Gen<int>]),
    identical(const [Gen], const [Gen]),
    identical(const [Gen<int>], const [Gen<num>]),
    identical(const {Ext.f: 1}, const {extF: 1}),
    identical(const {Gen<int>.new}, const {genNew}),
    identical(const C(Ext.f), const C(extF)),
    identical(const C(Gen<int>.new), const C(genNew)),
    identical(const C(Gen<int>.two), const C(Gen<int>.two)),
    identical(const C(Gen<int>.two), const C(Gen<num>.two)),
    identical(const C(Named<int>.wrap), const C(Named<int>.wrap)),
    identical(const C(Ext.same<int>), const C(Ext.same<int>)),
    identical(const C(Ext.same<int>), const C(Ext.same<num>)),
    identical(const C(App<int>.named), const C(App<int>.named)),
    identical(const C(C<int>.red), const C(C<int>.red)),
    identical(const C(AG<int>.new), const C(Gen<int>.new)),
    identical(const C(AI.new), const C(Gen<int>.new)),
  ]);
  print([
    const {Ext.f: 1}[Ext.f],
    const {Gen<int>.new: 1}[Gen<int>.new],
    const {Gen<int>: 1}[Gen<int>],
    const {Ext.f, Gen.new}.contains(Gen.new),
  ]);
  String test(Object? o) => switch (o) {
        Ext.f => 'Ext.f',
        Gen.two => 'Gen.two',
        const (Ext.f, 1) => 'rec',
        const [Ext.f] => 'list',
        const (Gen<int>) => 'type',
        const (Gen<int>.new) => 'new',
        _ => 'none',
      };
  print([
    test(Ext.f),
    test(Gen.two),
    test((Ext.f, 1)),
    test(const [Ext.f]),
    test(Gen<int>),
    test(Gen<int>.new),
    test(Gen.new)
  ]);
}
