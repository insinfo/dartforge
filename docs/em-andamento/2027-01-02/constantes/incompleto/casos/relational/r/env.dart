int value(int x) => x;
void main() {
  print(value(3) == int.fromEnvironment('size'));
  print('${String.fromEnvironment('name')} ${bool.hasEnvironment('size')} ${int.fromEnvironment('size', defaultValue: 4)}');
}
