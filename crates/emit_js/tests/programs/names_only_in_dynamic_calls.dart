// Named parameters whose names appear only in a dynamic call and in the
// declaration it reaches: the production profile shortens the keys, and both
// sides must agree without a static call, a written function type or a printed
// type that cites the name.
String greet(String who, {int onlyInDynamicCall = 1}) =>
    '$who $onlyInDynamicCall';

class Box {
  final int value;
  Box(this.value);
  int scaled({int onlyInTearOff = 10}) => value * onlyInTearOff;
  int call({int onlyInCallMethod = 100}) => value + onlyInCallMethod;
}

class Generic<T> {
  String show(T value, {bool onlyInGenericMember = false}) =>
      '$value $onlyInGenericMember';
}

@pragma('vm:never-inline')
@pragma('dart2js:noInline')
dynamic hide(Object? x) => x;

void main() {
  final dynamic f = hide(greet);
  print(f('a', onlyInDynamicCall: 2));
  print(f('b'));
  final dynamic box = hide(Box(5));
  final dynamic tearOff = box.scaled;
  print(tearOff(onlyInTearOff: 4));
  print(box.scaled(onlyInTearOff: 3));
  print(box(onlyInCallMethod: 7));
  print(hide(Generic<int>()).show(6, onlyInGenericMember: true));
  final dynamic closure = hide(({int? onlyInClosure}) => onlyInClosure);
  print(closure(onlyInClosure: 8));
  print(closure());
}
