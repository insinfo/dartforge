import 'dart:collection' as col;

import 'package:ngx_next/core.dart';

import 'binding_types_callbacks.dart';

class _Hidden {}

@Directive()
abstract class Generic<T> {
  @Input()
  List<T>? generic;
  @Input()
  List<int>? known;
  @Input()
  List<Builder>? elsewhere;
}

@Component(selector: 'typed-cmp', template: '')
class Typed extends Generic<int> {
  @Input()
  List<int> list = [3];
  @Input()
  Map<String, int>? map;
  @Input()
  Map<String, int>? spread;
  @Input()
  Builder? builder;
  final signal = input<List<col.Queue<int>>>([], alias: 'signal');
  @Input()
  Object? any;
  @Input()
  dynamic dyn;
  @Input()
  List<_Hidden>? hidden;
  @Input()
  set setter(Map<String, List<int>> v) {}
  @Input(transform: convert)
  List<int> converted = [];
  static List<int> convert(Object? v) => [];
  final both = model<List<String>>([]);
}

@Component(selector: 'required-cmp', template: '')
class Required {
  final changed = input.required<int, Map<String, int>>(transform: convertMap);
  static int convertMap(Map<String, int> v) => 1;
}

@Directive(selector: '[own]')
class Own<T> {
  @Input()
  List<T>? own;
  @Input()
  Map<String, String>? plainMap;
}
