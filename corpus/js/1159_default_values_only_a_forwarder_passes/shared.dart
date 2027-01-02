int quiet(int? x) => x == null ? 0 : 50;

abstract class Service {
  int serve([int Function(int?) call = quiet]);
}

class Mock implements Service {
  // The first file has the class, and only the parts make it.
  static String warm() => 'warm';

  @override
  dynamic noSuchMethod(Invocation i) => (i.positionalArguments[0] as int Function(int?))(7);
}
