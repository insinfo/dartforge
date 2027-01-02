// A plain enum, and nothing else that could keep the superclass constructor.
enum Color { red, green }

void main() {
  for (final c in Color.values) {
    print('${c.index} ${c.name} $c');
  }
}
