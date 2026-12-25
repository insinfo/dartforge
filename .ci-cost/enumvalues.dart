enum Color { red, green }
const all = Color.values;
const nested = [Color.values, [Color.red]];
class Holder {
  static const items = Color.values;
  final List<Color> list;
  const Holder([this.list = Color.values]);
}
void main() {
  const local = Color.values;
  print(all.length + nested.length + Holder.items.length + local.length);
  print(const Holder().list);
}
