const a = 1;
const b = a!;
void main() {
  switch (1) {
    case const (a!):
      print('match');
  }
  print(b);
}
