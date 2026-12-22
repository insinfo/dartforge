// An enum's superclass is `_Enum`, which implements `name`, `index` and
// `toString` through the private `_name` and `_enumToString` of `dart:core`.
// With `noSuchMethod` in the enum, those two members got `noSuchMethod`
// forwarders that replaced the inherited implementations: `toString`, `name`,
// `values.byName` and `asNameMap` threw `NoSuchMethodError`, at every level.
// The forwarder of an interface setter `index` hid `_Enum`'s getter `index`
// in the same way (the missing getter half looked for no superclass). Ordinary
// classes that extend SDK classes and another library's private members
// (throwing forwarders) keep working.
import 'dart:collection';
import 'l372_lib.dart';

// An enum with `noSuchMethod` and no interface.
enum Simples {
  a,
  b;

  @override
  dynamic noSuchMethod(Invocation i) => 'nsm ${i.memberName}';
}

// With an interface whose members the enum leaves to `noSuchMethod`.
abstract class Rotulo {
  String rotulo();
  int get peso;
}

enum ComInterface implements Rotulo {
  x,
  y;

  @override
  dynamic noSuchMethod(Invocation i) =>
      i.memberName == #peso ? 7 : 'nsm ${i.memberName}';
}

// With a mixin.
mixin Conta {
  int vezes(int n) => n * 2;
}

enum ComMixin with Conta {
  m;

  @override
  dynamic noSuchMethod(Invocation i) => null;
}

// Values with arguments, a constructor, a field, a method and a getter.
enum ComArgs implements Rotulo {
  um(1, 'u'),
  dois(2, 'd');

  final int n;
  final String s;
  const ComArgs(this.n, this.s);

  int dobro() => n * 2;
  String get descricao => '$name:$n:$s';

  @override
  dynamic noSuchMethod(Invocation i) =>
      i.memberName == #peso ? n * 10 : 'nsm ${i.memberName}';
}

// An interface setter named like `_Enum`'s getter `index`: its forwarder
// needs the inherited getter next to it, or it hides `index`.
abstract class SetIndice {
  set index(int v);
}

enum ComSetter implements SetIndice {
  s1,
  s2;

  @override
  dynamic noSuchMethod(Invocation i) => 0;
}

// Ordinary classes that extend SDK classes and define `noSuchMethod`.
class MeuErro extends Error {
  @override
  dynamic noSuchMethod(Invocation i) => 'nsm';
}

class MinhaExcecao implements Exception {
  @override
  String toString() => 'MinhaExcecao';
  @override
  dynamic noSuchMethod(Invocation i) => 'nsm';
}

class MinhaLista extends ListBase<int> {
  final List<int> _d = [1, 2, 3];
  @override
  int get length => _d.length;
  @override
  set length(int n) => _d.length = n;
  @override
  int operator [](int i) => _d[i];
  @override
  void operator []=(int i, int v) => _d[i] = v;
  @override
  dynamic noSuchMethod(Invocation i) => 'nsm';
}

class MeuIteravel extends Iterable<int> {
  @override
  Iterator<int> get iterator => [4, 5].iterator;
  @override
  dynamic noSuchMethod(Invocation i) => 'nsm';
}

// Another library's private members: throwing forwarders.
class ImplPriv implements Priv {
  @override
  dynamic noSuchMethod(Invocation i) => 42;
}

String t(Object? Function() f) {
  try {
    return '${f()}';
  } catch (e) {
    return 'erro ${e.runtimeType}';
  }
}

String qual(Simples s) => switch (s) {
      Simples.a => 'é a',
      Simples.b => 'é b',
    };

void main() {
  print(t(() => '${Simples.a} ${Simples.b.name} ${Simples.b.index}'));
  print(t(() => '${Simples.values} ${Simples.values.byName('b')}'));
  print(t(() => '${qual(Simples.a)} ${qual(Simples.b)}'));
  print(t(() => Enum.compareByIndex(Simples.a, Simples.b)));
  print(t(() => (Simples.a as dynamic).naoExiste));
  print(t(() => '${ComInterface.y} ${ComInterface.y.name} ${ComInterface.x.index}'));
  Rotulo r = ComInterface.x;
  print(t(() => '${r.rotulo()} ${r.peso}'));
  print(t(() => ComInterface.values.byName('y').toString()));
  print(t(() => '${ComMixin.m} ${ComMixin.m.name} ${ComMixin.m.vezes(3)}'));
  print(t(() => '${ComArgs.dois} ${ComArgs.dois.name} ${ComArgs.dois.index}'));
  print(t(() => '${ComArgs.um.dobro()} ${ComArgs.dois.descricao}'));
  Rotulo ra = ComArgs.um;
  print(t(() => '${ra.rotulo()} ${ra.peso}'));
  print(t(() => switch (ComArgs.values.byName('um')) {
        ComArgs.um => 'um',
        ComArgs.dois => 'dois',
      }));
  print(t(() => '${ComArgs.values.asNameMap().keys}'));
  print(t(() => '${MeuErro().stackTrace} ${(MeuErro() as dynamic).foo}'));
  print(t(() => '${MinhaExcecao()} ${(MinhaExcecao() as dynamic).foo}'));
  print(t(() => '${MinhaLista()} ${MinhaLista().reversed.toList()}'));
  print(t(() => '${MeuIteravel().toList()} ${MeuIteravel()}'));
  print(t(() => '${ComSetter.s2.index} ${ComSetter.s2} ${ComSetter.s1.name}'));
  SetIndice si = ComSetter.s2;
  print(t(() => si.index = 9));
  print(t(() => '${ComSetter.s2.index} ${ComSetter.values.byName('s2').index}'));
  final ip = ImplPriv();
  print(t(() => '${ip.pub()} ${chamaPrivado(ip)} ${lePrivado(ip)}'));
}
