// Constant sets and maps keyed by numbers, accepted on the web only: there a
// number is a JavaScript number, so a finite double with no fraction is a key
// like an int (dart2js and dartdevc take these programs; the VM refuses every
// double key). The output to match is dart2js's.
import 'web_number_keys/legacy.dart' as legacy;

const zero = {0.0: 'a'};
const minusZero = {-0.0: 'b'};
const one = {1.0};
const big = {1e300: 'c'};
const inRecord = {(0.0, 1): 'd'};
const spread = {...[2.0]};

void main() {
  print(zero);
  print(zero[0]);
  print(minusZero.length);
  print(one.contains(1));
  print(one.length);
  print(big[1e300]);
  print(inRecord[(0, 1)]);
  print(spread.contains(2));
  print(legacy.kind(1.0));
  print(legacy.kind(2));
}
