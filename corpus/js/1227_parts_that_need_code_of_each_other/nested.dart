import 'made.dart';

int ofInner() => 20;

class Inner {
  final int n;
  Inner(this.n);
  String text() => 'inner ${n + ofInner()}';
}

int run(Plain p) => p.getter + ofInner();
