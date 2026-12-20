// Named parameters whose names appear only as the symbols of a
// `Function.apply`, which finds the shortened keys at run time.
String greet(String who, {int onlyInApply = 1, String? otherInApply}) =>
    '$who $onlyInApply $otherInApply';

class Box {
  final int value;
  Box(this.value);
  int scaled({required int onlyInAppliedTearOff}) =>
      value * onlyInAppliedTearOff;
}

void main() {
  print(Function.apply(greet, ['a'], {#onlyInApply: 2}));
  print(Function.apply(greet, ['b'], {#otherInApply: 'c', #onlyInApply: 3}));
  print(Function.apply(greet, ['d']));
  print(Function.apply(Box(5).scaled, [], {#onlyInAppliedTearOff: 4}));
  try {
    Function.apply(greet, ['e'], {#declaredNowhere: 1});
    print('accepted');
  } on NoSuchMethodError {
    print('refused');
  }
}
