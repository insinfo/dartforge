// ignore_for_file: avoid_dynamic_calls, deprecated_member_use, unnecessary_cast, unnecessary_type_check
import 'dart:html';

@pragma('dart2js:noInline')
T id<T>(T x) => x;

Future<void> main() async {
  print(window.navigator.userAgent.isNotEmpty); print(window.document is HtmlDocument); print(window.location.protocol); print(window.history.length > 0); print(window.performance.now() > 0); print(window.screen!.width! > 0);
  print('END');
}
