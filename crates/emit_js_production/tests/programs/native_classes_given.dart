// Objects of classes that the program does not name and that come only from
// the types of the members it uses: `sheet` is a `StyleSheet`, whose object is
// a `CssStyleSheet`, and its `cssRules` creates a `_CssRuleList`. All the
// members used here are of JavaScript, by `dynamic`.
// ignore_for_file: avoid_dynamic_calls
import 'dart:html';
import 'dart:js_interop';

@JS()
external JSAny? make(String kind);

void main() {
  final style = make('HTMLStyleElement') as StyleElement;
  final dynamic sheet = style.sheet;
  print(sheet.cssRules.length);
  for (final rule in sheet.cssRules) {
    print('${rule.cssText} ${rule.selectorText}');
  }
  sheet.disabled = true;
  print('${sheet.disabled} ${sheet.cssRules.isEmpty} ${sheet.cssRules is List}');
}
