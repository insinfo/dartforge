// erro-de-compilacao
void greet(String name, {required int times}) {
  print(name * times);
}

void main() {
  greet('a');
  greet(1, times: 2);
}
