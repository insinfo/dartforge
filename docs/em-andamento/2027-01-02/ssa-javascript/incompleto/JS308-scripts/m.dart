int count(List<int> xs, int every) {
  var n = 0;
  for (final x in xs) {
    if (x % every == 0) n++;
  }
  return n;
}

void main() {
  final xs = [for (var i = 0; i < 100000; i++) i * 7 & 0xffff];
  final every = DateTime.now().year > 3000 ? 3 : 7;
  var s = 0;
  for (var k = 0; k < 400; k++) {
    s += count(xs, every);
  }
  print(s);
  print('DONE');
}
