// What `yield*` takes when the function does not say it.
dynamic items(dynamic d) sync* { yield 1; yield* d; }
Object others(dynamic d) sync* { yield* d; }
Stream<int> events(dynamic d) async* { yield* d; }
dynamic anyEvents(dynamic d) async* { yield* d; }
void main() async {
  print(items([2, 3]));
  for (final f in [items, others]) { try { print(f(3)); print((f(3) as Iterable).toList()); } catch (e) { print('${e is TypeError} ${e is NoSuchMethodError}'); } }
  for (final f in [events, anyEvents]) { try { print(await (f([1]) as Stream).toList()); } catch (e) { print('${e is TypeError} ${e is NoSuchMethodError}'); } }
}
