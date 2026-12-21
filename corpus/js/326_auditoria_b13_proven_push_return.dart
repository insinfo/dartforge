// Attacks: `add(v)` -> `push(v)` on proven arrays (577722bb, call.rs).
// JSArray.add returns undefined (void, printed as null); Array.prototype.push
// returns the new length. A void-returning arrow whose body is `xs.add(v)`,
// called dynamically, exposes the value: the VM prints null.

final List<int> top = [];

class Holder {
  final List<String> items = [];
  static final List<double> statics = [];

  void Function() adder() => () => items.add('a');
  void addThis() => this.items.add('t');
}

void topAdd() => top.add(1);

void main() {
  Function f = () => top.add(1);
  print(f());
  print(f());
  Function g = topAdd;
  print(g());
  final local = <int>[];
  Function h = () => local.add(5);
  print(h());
  final holder = Holder();
  Function i = holder.adder();
  print(i());
  Function j = holder.addThis;
  print(j());
  Function k = () => Holder.statics.add(1.5);
  print(k());
  Function l = () => holder.items.add('other');
  print(l());
  dynamic viaDynamic = () => top.add(9);
  print(viaDynamic());
  final results = [for (var n = 0; n < 2; n++) (() => local.add(n) as dynamic)()];
  print(results);
  print('${top.length} ${local.length} ${holder.items.length} ${Holder.statics.length}');
  Object? Function() casted = () {
    return (() => top.add(2))() as Object?;
  };
  print(casted());
}
