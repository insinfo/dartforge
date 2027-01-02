// ignore_for_file: avoid_dynamic_calls, deprecated_member_use, unnecessary_cast, unnecessary_type_check
import 'dart:html';

@pragma('dart2js:noInline')
T id<T>(T x) => x;

Future<void> main() async {
  print([window].whereType<EventTarget>().length); print(<Window>[window].first == window); final Object l = id(<Object>[window]); print((l as List).cast<Window>().first.innerHeight! > 0);
  print('END');
}
