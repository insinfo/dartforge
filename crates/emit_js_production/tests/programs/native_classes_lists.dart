// A list of the browser lives in every program that uses `List`, without one
// object of it: what such a list would give (`TextTrackCueList` its cues) does
// not enter the program. Here only the list of rules arrives.
// ignore_for_file: avoid_dynamic_calls
import 'dart:html';

void main() {
  final style = document.createElement('style');
  document.append(style);
  final dynamic object = style;
  final dynamic sheet = object.sheet;
  print('${sheet.cssRules.first.cssText} ${sheet.cssRules[0].cssText}');
  // A cue has a `text` too.
  print('${object.text} ${sheet.cssRules.length}');
}
