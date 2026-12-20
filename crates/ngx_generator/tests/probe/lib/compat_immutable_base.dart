import 'package:ngx_next/compat/ngdart/angular.dart';

enum Level {
  low,
  high('x');

  const Level([this.label = '']);
  final String label;
  static String all = '';
  static const first = 'first';
}

class Texts {
  static const title = 'title';
  static final other = 'other';
  static String mutable = '';
  static String get computed => '';
  static String format() => '';
}

class Inherits extends Texts {}

mixin Named {
  final named = 'named';
  String get nickname => '';
}

class Parent {
  final fixed = 'fixed';
  String mutable = '';
  String describe() => '';
  final String overridden = '';
}

@Directive(selector: '[inputs]')
class Inputs {
  @Input()
  Object? a;
  @Input()
  Object? b;
  @Input()
  Object? c;
  @Input()
  Object? d;
  @Input()
  Object? e;
  @Input()
  Object? f;
}
