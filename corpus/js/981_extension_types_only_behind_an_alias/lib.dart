typedef FarAlias = Far;
typedef FarClassAlias = FarClass;
typedef FarRedirectAlias = FarRedirect;
typedef FarStaticAlias = FarStatic;

extension type Far(int value) {
  Far.twice(int value) : this(value * 2);
}

extension type FarRedirect(Object? data) {
  factory FarRedirect.make(Object? x) {
    print('far redirect $x');
    return FarRedirect(x);
  }
}

extension type FarStatic(int value) {
  static String name() => 'far static';
  static int count = 41;
}

class FarClass {
  static String name() => 'far class';
  static final int first = 7;
}
