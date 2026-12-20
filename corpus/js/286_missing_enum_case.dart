// erro-de-compilacao
enum Color { red, green, blue }

String name(Color c) => switch (c) {
  Color.red => 'red',
  Color.green => 'green',
};

void main() {
  print(name(Color.blue));
}
