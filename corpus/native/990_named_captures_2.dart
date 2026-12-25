// The body of the official test named_captures_2_test; the VM 3.6.2 ends it with an error.
void assertThrows(void Function() f) {
  try {
    f();
  } catch (_) {
    return;
  }
  throw 'no error';
}

void test() {
  RegExp(r"(?<$𐒤>a)");
  RegExp("(?<a\uD801\uDCA4>.)");
  RegExp(r"(?<a\uD801\uDCA4>.)");
  assertThrows(() => RegExp("(?<a\uD801>.)"));
  assertThrows(() => RegExp(r"(?<a\uD801>.)"));
  assertThrows(() => RegExp("(?<a\uDCA4>.)"));
  assertThrows(() => RegExp(r"(?<a\uDCA4>.)"));
  RegExp("(?<a\u{104A4}>.)");
  RegExp(r"(?<a\u{104A4}>.)");
  assertThrows(() => RegExp("(?<a\u{10FFFF}>.)"));
  assertThrows(() => RegExp(r"(?<a\u{10FFFF}>.)"));
  assertThrows(() => RegExp(r"(?<a\\u{110000}>.)"));
}

void main() {
  try {
    test();
    print('passed');
  } catch (e) {
    print(e);
  }
}
