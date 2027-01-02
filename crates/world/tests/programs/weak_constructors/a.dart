import 'shared.dart';

void run() {
  print(weak(Made.new)!());
  print(weak(Implicit.new)!());
}
