// The two zeros are equal, also when a constant compares them: in a constant
// text, in a condition and alone.
const same = 0.0 == -0.0, different = 0.0 != -0.0;
const text = '$same $different ${-0.0 == 0} ${0.0 == -0.0} ${0.0 < -0.0} ${0.0 <= -0.0} ${double.nan == double.nan}';
const chosen = 0.0 == -0.0 ? 'equal' : 'not equal';

Object? hide(Object? x) => x;

void main() {
  const local = -0.0 == 0.0;
  print('$local $same');
  print(text);
  print(chosen);
  print([same, different, local, hide(0.0) == hide(-0.0), hide(-0.0) == 0]);
}
