// erro-de-compilacao
int length(String? v) {
  switch (v) {
    case 'a':
      return 1;
    case final x:
      return x.length;
  }
}

void main() {
  print(length('b'));
}
