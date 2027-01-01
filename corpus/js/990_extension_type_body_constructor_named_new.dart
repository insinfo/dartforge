// The constructor of the body of an extension type declared as `E.new`, and a redirection to
// `this.new`: both name the unnamed constructor, here with a private primary one.
extension type G._(int v) {
  G.new(int v, [int times = 1]) : this._(v * times);
  G.next(int v) : this.new(v + 1);
  G.double(int v) : this.new(v, 2);
}

extension type H<T>._(T v) {
  factory H.new(T v, {String tag = 'none'}) {
    print('$T $tag');
    return H._(v);
  }
  factory H.again(T v) = H<T>.new;
  const H.value(this.v);
}

extension type const C._(int v) {
  const C.new(int v) : this._(v);
  const C.next(int v) : this.new(v + 1);
  static const C one = C(1);
}

typedef A = G;
typedef B<X> = H<List<X>>;

void main() {
  print(G(2, 3).v);
  print(G.new(2, 3).v);
  print(G.next(4).v);
  print(G.double(4).v);
  print(A(5).v);
  print(A.new(5, 2).v);
  final tear = G.new;
  print(tear(6, 2).v);
  print(H(1).v);
  print(H.new('a', tag: 'b').v);
  print(H<num>.again(2).v);
  print(B<int>([3]).v);
  final generic = H.new;
  print(generic<bool>(true, tag: 'c').v);
  print(C.one.v);
  print(const C.next(1).v);
  print(identical(const C.new(2), const C.next(1)));
}
