const big = 1152921504606846976;
const double zero = -0.0, large = 1e21;
const Object boxed = 1152921504606846976;
const text = "$big";
const list = [1152921504606846976];

class K {
  static const k = 2305843009213693952;
  final num n;
  const K(this.n);
}

num id(num n) => n;

void main() {
  const local = 4611686018427387904;
  const localZero = -0.0;
  final f = 1152921504606846976;
  var v = 1152921504606846976;
  print("$big");
  print("${1152921504606846976}");
  print("${(1152921504606846976)}");
  print("$zero $localZero ${-0.0}");
  print("$large ${1e21}");
  print("$boxed");
  print("$local");
  print("${K.k}");
  print("$f");
  print("$v");
  print("${big * 2}");
  print("${big + 0}");
  print(big.toString());
  print(big);
  print(1152921504606846976);
  print("$text");
  print("${id(big)}");
  print("${const K(big).n}");
  print("${list[0]}");
  print("a${1152921504606846976}b${big}c");
  print('' "$big" + "$big");
  print("${true ? big : 0}");
  print([big]);
  print("$big".length);
  print(big.toStringAsFixed(0));
  StringBuffer b = StringBuffer(big)..write(big);
  print(b);
  const bool t = true;
  print("$t ${null} ${1.0} ${3}");
}
