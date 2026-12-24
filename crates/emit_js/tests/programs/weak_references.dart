class Box {
  final int value;
  Box(this.value);
}

/// `WeakReference` and `Finalizer`, which the tests also run without the
/// `WeakRef` and `FinalizationRegistry` of JavaScript.
void main() {
  final box = Box(7);
  final reference = WeakReference<Box>(box);
  print(reference.target?.value);
  print(identical(reference.target, box));
  final Object erased = reference;
  print(erased is WeakReference<Box>);
  print(erased is WeakReference<String>);

  final finalizer = Finalizer<String>((token) => print('finalized $token'));
  final detach = Object();
  finalizer.attach(box, 'first', detach: detach);
  finalizer.attach(box, 'second');
  finalizer.detach(detach);
  finalizer.detach(Object());
  final Finalizer<Object> covariant = finalizer;
  try {
    covariant.attach(box, 3);
  } on TypeError {
    print('the token is still checked');
  }
  print(box.value);
}
