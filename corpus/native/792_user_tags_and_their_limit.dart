// Construct Default first and read the getter first in a child. Both count the
// canonical default against 256, while the public constant remains 64. Check
// the boundary, repeated lookups at capacity, error type and message, current
// tag restoration, and independent current tags and quotas across isolates.
import 'dart:developer';
import 'dart:isolate';

String fill() {
  var count = 0;
  try {
    while (count < 300) {
      UserTag('tag$count');
      count++;
    }
    return 'missing limit';
  } catch (e) {
    return '$count ${e.runtimeType} $e';
  }
}

String child() {
  final initial = getCurrentTag();
  final limit = fill();
  return '${initial.label} ${identical(initial, UserTag("Default"))} $limit';
}

Future<void> main() async {
  final first = UserTag('Default');
  print([identical(first, UserTag.defaultTag), identical(first, getCurrentTag())]);
  print(UserTag.maxUserTags);
  print(fill());
  final last = UserTag('tag254');
  print([identical(first, UserTag('Default')), identical(last, UserTag('tag254'))]);
  print([identical(first, last.makeCurrent()), getCurrentTag().label]);
  print(await Isolate.run(child));
  print([identical(last, first.makeCurrent()), getCurrentTag().label]);
  try {
    UserTag('extra');
  } on UnsupportedError catch (e) {
    print(e.message);
  }
}
