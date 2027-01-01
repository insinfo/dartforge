// `p.E.new(…)` creates the extension type behind an import prefix, also through an alias and with
// type arguments: the written name of the unnamed constructor is not a member of a `Type`.
import 'lib.dart' as p;

const called = p.Far(1);
const written = p.Far.new(2);
const aliased = p.FarAlias(3);
const withType = p.One<int>(4);
const withTypeWritten = p.One<int>.new(5);
const next = p.Named.next(5);
const explicit = const p.One<int>(7);
const tearOff = p.Far.new;

@p.Far(1)
void constants([p.Far x = const p.Far(8), p.One<int> y = const p.One(9)]) {
  const local = p.Far(10);
  const localWithType = p.One<int>(11);
  print([called, written, aliased, withType, withTypeWritten, next, explicit]);
  print([x, y, local, localWithType]);
  print(const <p.Far, int>{p.Far(1): 1, p.FarAlias.new(2): 2});
  print(tearOff(12).value);
}

void main() {
  constants();
  print(p.Far.new(1).value);
  print(p.Far.next(1).value);
  print(const p.Far.new(3).value);
  print(p.FarAlias.new(4).value);
  print(p.Box<int>.new([5]).items);
  print(p.Box.new(['a']).type);
  print(p.Boxes<int>.new([
    <int>[6]
  ]).items);
  print(p.Boxes<int>.new([
    <int>[6]
  ]).type);
  print(p.Boxes.new([
    <num>[7]
  ]).type);
  print(p.Same<int>.new([8]).type);
  print(p.Checked.new('b').value);
  print(p.CheckedAlias.new('c').value);
  print([9, 10].map((x) => p.Far.new(x).value).toList());
}
