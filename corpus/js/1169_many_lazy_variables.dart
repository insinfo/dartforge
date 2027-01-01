// JS300. A library with more lazily initialized variables than the production
// runtime keeps in an ordinary object (64, here the 62 of the top and the 24 of
// the class): each is still initialized once, at its first read or write, and
// keeps what is written to it.
final List<String> log = [];

T init<T>(String name, T value) {
  log.add(name);
  return value;
}

String flush() {
  final text = log.join(' ');
  log.clear();
  return text;
}

final List<int> v0 = init('v0', [0, 1]);
int v1 = init('v1', 1);
String? v2 = init('v2', null);
final int v3 = init('v3', v7 + 1);
final List<int> v4 = init('v4', [4, 1]);
int v5 = init('v5', 5);
String? v6 = init('v6', null);
final int v7 = init('v7', v11 + 1);
final List<int> v8 = init('v8', [8, 1]);
int v9 = init('v9', 9);
String? v10 = init('v10', null);
final int v11 = init('v11', v15 + 1);
final List<int> v12 = init('v12', [12, 1]);
int v13 = init('v13', 13);
String? v14 = init('v14', null);
final int v15 = init('v15', v19 + 1);
final List<int> v16 = init('v16', [16, 1]);
int v17 = init('v17', 17);
String? v18 = init('v18', null);
final int v19 = init('v19', v23 + 1);
final List<int> v20 = init('v20', [20, 1]);
int v21 = init('v21', 21);
String? v22 = init('v22', null);
final int v23 = init('v23', v27 + 1);
final List<int> v24 = init('v24', [24, 1]);
int v25 = init('v25', 25);
String? v26 = init('v26', null);
final int v27 = init('v27', v31 + 1);
final List<int> v28 = init('v28', [28, 1]);
int v29 = init('v29', 29);
String? v30 = init('v30', null);
final int v31 = init('v31', v35 + 1);
final List<int> v32 = init('v32', [32, 1]);
int v33 = init('v33', 33);
String? v34 = init('v34', null);
final int v35 = init('v35', v39 + 1);
final List<int> v36 = init('v36', [36, 1]);
int v37 = init('v37', 37);
String? v38 = init('v38', null);
final int v39 = init('v39', v43 + 1);
final List<int> v40 = init('v40', [40, 1]);
int v41 = init('v41', 41);
String? v42 = init('v42', null);
final int v43 = init('v43', v47 + 1);
final List<int> v44 = init('v44', [44, 1]);
int v45 = init('v45', 45);
String? v46 = init('v46', null);
final int v47 = init('v47', v51 + 1);
final List<int> v48 = init('v48', [48, 1]);
int v49 = init('v49', 49);
String? v50 = init('v50', null);
final int v51 = init('v51', v55 + 1);
final List<int> v52 = init('v52', [52, 1]);
int v53 = init('v53', 53);
String? v54 = init('v54', null);
final int v55 = init('v55', v59 + 1);
final List<int> v56 = init('v56', [56, 1]);
int v57 = init('v57', 57);
String? v58 = init('v58', null);
final int v59 = init('v59', 1000);

class C {
  static final List<int> s0 = init('s0', [0]);
  static int n0 = init('n0', 0);
  static final List<int> s1 = init('s1', [1]);
  static int n1 = init('n1', 1);
  static final List<int> s2 = init('s2', [2]);
  static int n2 = init('n2', 2);
  static final List<int> s3 = init('s3', [3]);
  static int n3 = init('n3', 3);
  static final List<int> s4 = init('s4', [4]);
  static int n4 = init('n4', 4);
  static final List<int> s5 = init('s5', [5]);
  static int n5 = init('n5', 5);
  static final List<int> s6 = init('s6', [6]);
  static int n6 = init('n6', 6);
  static final List<int> s7 = init('s7', [7]);
  static int n7 = init('n7', 7);
  static final List<int> s8 = init('s8', [8]);
  static int n8 = init('n8', 8);
  static final List<int> s9 = init('s9', [9]);
  static int n9 = init('n9', 9);
  static final List<int> s10 = init('s10', [10]);
  static int n10 = init('n10', 10);
  static final List<int> s11 = init('s11', [11]);
  static int n11 = init('n11', 11);
}

bool ready = false;
final int once = ready ? init('once', 7) : throw StateError('not ready');

void main() {
  print([v0[0], v1, v2, v4[1], flush()]);
  print([v3, flush()]);
  v5 += 10;
  v9 = 90;
  v6 ??= 'set';
  v6 ??= 'again';
  v13++;
  print([v5, v9, v6, v13, flush()]);
  C.n0 += 5;
  C.n1 = 50;
  C.s0.add(1);
  print([C.n0, C.n1, C.n2, C.s0, C.s11, flush()]);
  for (var i = 0; i < 2; i++) {
    try {
      print([once, flush()]);
    } on StateError catch (e) {
      print([e.message, flush()]);
    }
    ready = true;
  }
  var sum = 0;
  for (var i = 0; i < 1000; i++) {
    v5 += i & 3;
    C.n0 ^= v5;
    sum += v0[i & 1] + C.s0[i & 1] + v17;
  }
  print([sum, v5, C.n0, flush()]);
  print([
    v0,
    v1,
    v2,
    v3,
    v4,
    v5,
    v6,
    v7,
    v8,
    v9,
    v10,
    v11,
    v12,
    v13,
    v14,
    v15,
    v16,
    v17,
    v18,
    v19,
    v20,
    v21,
    v22,
    v23,
    v24,
    v25,
    v26,
    v27,
    v28,
    v29,
    v30,
    v31,
    v32,
    v33,
    v34,
    v35,
    v36,
    v37,
    v38,
    v39,
    v40,
    v41,
    v42,
    v43,
    v44,
    v45,
    v46,
    v47,
    v48,
    v49,
    v50,
    v51,
    v52,
    v53,
    v54,
    v55,
    v56,
    v57,
    v58,
    v59
  ]);
  print([
    C.s0,
    C.n0,
    C.s1,
    C.n1,
    C.s2,
    C.n2,
    C.s3,
    C.n3,
    C.s4,
    C.n4,
    C.s5,
    C.n5,
    C.s6,
    C.n6,
    C.s7,
    C.n7,
    C.s8,
    C.n8,
    C.s9,
    C.n9,
    C.s10,
    C.n10,
    C.s11,
    C.n11
  ]);
  print(flush());
}
