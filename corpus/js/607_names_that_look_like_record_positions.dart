// Only canonical positive decimal getter names designate positions. Covers
// valid positions, leading zeros, zero itself and a named field whose spelling
// resembles a positional field.
extension Extra on (int, int) {
  int get $01 => 31;
  int get $002 => 32;
  int get $0 => 30;
}

void main() {
  final pair = (10, 20);
  print(pair.$1);
  print(pair.$2);
  print(pair.$01);
  print(pair.$002);
  print(pair.$0);
  final named = (10, $01: 40);
  print(named.$01);
}
