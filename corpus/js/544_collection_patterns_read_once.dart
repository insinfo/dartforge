// List and map patterns: the written type arguments are tested, `[]` comes first and
// `containsKey` only after a null value that may be one, and what was read is
// not read again by the next cases.
import 'dart:collection';
class M<K, V> extends MapBase<K, V> {
  final Map<K, V> i; M(this.i);
  V? operator [](Object? k) { print('[] $k'); return i[k]; }
  void operator []=(K k, V v) => i[k] = v;
  void clear() {}
  Iterable<K> get keys => i.keys;
  V? remove(Object? k) => i.remove(k);
  bool containsKey(Object? k) { print('contains $k'); return i.containsKey(k); }
}
void t(String n, Object? o) => print('$n $o');
void main() {
  final a = M<String, int>({'a': 1});
  if (a case {'a': var x}) t('1', x);
  if (a case {'b': var x}) t('2', x); else t('2', 'no');
  final b = M<String, int?>({'a': null});
  if (b case {'a': var x}) t('3', x);
  if (b case {'b': var x}) t('4', x); else t('4', 'no');
  Object o = b;
  if (o case {'a': var x}) t('5', x);
  if (o case {'b': var x}) t('6', x); else t('6', 'no');
  dynamic d = a;
  if (d case {'a': var x}) t('7', x);
  if (d case {'b': _}) t('8', 'yes'); else t('8', 'no');
  if (o case <String, int?>{'a': null}) t('9', 'yes');
  if (o case <String, int>{'a': _}) t('10', 'yes'); else t('10', 'no');
  if (o case <int, Object?>{'a': _}) t('11', 'yes'); else t('11', 'no');
  Object l = <int>[1];
  if (l case <String>[var z]) t('12', z); else t('12', 'no');
  if (l case <num>[var z]) t('13', z);
  if (a case {'a': 1, 'b': 2}) t('14', 'yes'); else t('14', 'no');
  if (a case {'a': > 5}) t('15', 'yes'); else t('15', 'no');
  var {'a': q} = a;
  t('16', q);
  try { var {'zz': q} = a; t('17', q); } catch (e) { t('17', e); }
  try { var {'zz': q} = b; t('18', q); } catch (e) { t('18', e); }
  t('19', switch (a) { {'c': _} => 'c', {'a': 2} => 'a2', {'a': var v} => 'a$v', _ => 'none' });
  t('20', switch (b) { {'c': _} => 'c', {'a': 2} => 'a2', {'a': var v} => 'a$v', _ => 'none' });
  switch (a) { case {'c': 1}: case {'a': 1}: t('21', 'hit'); default: t('21', 'none'); }
  if (a case {'a': int v} && {'a': 1}) t('22', v);
  Map<Never, Never> e = {};
  if (e case {'a': var _}) t('23', 'yes'); else t('23', 'no');
}
