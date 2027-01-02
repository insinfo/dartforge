import 'shared.dart';

void run() {
  final List<Object Function()> create = [OfMain.new, Made.new, Implicit.new];
  print([for (final c in create) c()]);
}
