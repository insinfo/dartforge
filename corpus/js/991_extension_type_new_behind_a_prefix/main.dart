// `p.E.new(…)` creates the extension type behind an import prefix, also through an alias and with
// type arguments: the written name of the unnamed constructor is not a member of a `Type`.
import 'lib.dart' as p;

void main() {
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
