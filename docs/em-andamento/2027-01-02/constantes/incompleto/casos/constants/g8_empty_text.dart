const s0 = '';
const s1 = '$s0$s0';
const s2 = '$s1$s1';
const s3 = '$s2$s2';
const s4 = '$s3$s3';
const s5 = '$s4$s4';
const s6 = '$s5$s5';
const s7 = '$s6$s6';
const s8 = '$s7$s7';
const s9 = '$s8$s8';
const s10 = '$s9$s9';
void main() {
  print('[${s10}]');
  print(const bool.fromEnvironment(s10));
}
