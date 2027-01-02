import 'shared.dart';

void run() {
  print(weak(neverUsed) == null);
  print(used());
}
