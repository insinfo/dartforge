// Attacks `finish_this_fields`, which rewrites the method's JS text by
// searching the placeholder `t$hf<i>_`: a field read once has its single
// occurrence replaced with `this.<field>` (replacen). If a placeholder was
// emitted and then DISCARDED (an inlined getter that fails half-way, here
// `q`: `v` is emitted, then `t.flags` resolves to an override in SubData and
// the inline gives up), any other text equal to the placeholder (a string
// literal, a property named `t$hf0_`) is the only occurrence left and would
// be rewritten. Also covers names with `$` that collide with the prefix.

class Data {
  int get flags => 1;
}

class SubData extends Data {
  @override
  int get flags => 2;
}

class Odd {
  final String t$hf0_ = 'prop0';
  final String t$hf1_ = 'prop1';
}

class K<T extends Data> {
  final int v;
  final T t;
  K(this.v, this.t);
  bool get q => v == t.flags; // inline attempted, may bail after `v`
}

class K2 extends K<SubData> {
  final Odd odd = Odd();
  K2() : super(2, SubData());

  String withString() {
    final r = q;
    return '$r t\$hf0_ t\$hf1_ t\$hf2_';
  }

  String withProperty() {
    final r = q;
    return '$r ${odd.t$hf0_} ${odd.t$hf1_}';
  }

  String withLocal() {
    final r = q;
    var t$hf0_ = 'local0';
    final xt$hf1_ = 'local1';
    return '$r ${t$hf0_} ${xt$hf1_} $v';
  }

  String withParam(String t$hf0_) {
    final r = q;
    return '$r ${t$hf0_}';
  }

  // A local whose JS name (`t$hf0_$`) contains the placeholder exactly once.
  String withUnusedLocal() {
    final r = q;
    // ignore: unused_local_variable
    var t$hf0_ = 'unused';
    return '$r unused-local';
  }

  // The placeholder's own delimiter (a control character) inside strings.
  String withControl() {
    final r = q;
    final s = '\u{1}0\u{1} \u00011\u0001 \x010\x01';
    final raw = r'0'; // raw control characters in the source
    return '$r ${s.length} ${s.codeUnits.join(',')} ${raw.codeUnits.join(',')}';
  }

  // Only the string mentions placeholder 1 (the field `t`).
  String withString1() {
    final r = q;
    return '$r t\$hf1_';
  }
}

void main() {
  final k = K2();
  print(k.withString());
  print(k.withProperty());
  print(k.withLocal());
  print(k.withParam('param0'));
  print(k.withUnusedLocal());
  print(k.withString1());
  print(k.withControl());
  print(K<Data>(1, Data()).q);
}
