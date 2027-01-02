import 'shared.dart';

Object? take(Function? f) => f!();

void run() {
  show('from another part', () => weak(ofPart)!());
  show('static method of a part', () => weak(PartStatics.method)!());
  show('field of an object of a part', () => Kept().value);
}
