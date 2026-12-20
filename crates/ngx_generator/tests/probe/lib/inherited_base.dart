import 'package:ngx_next/core.dart';
import 'inherited_token.dart';
import 'inherited_util.dart';
import 'inherited_util.dart' as util;

Object? own(Object? v) => '<$v>';

mixin Queries {
  @ViewChild(Labelled)
  Object? labelled;

  @ViewChild('el', read: label)
  Object? text;

  @ViewChildren(util.Service)
  Object? services;
}

@Directive(selector: '[base]')
class Base {
  Base(this.service, [util.Service? other, List<util.Service>? more])
      : same = identical(service, other);

  final Service service;
  final bool same;

  @Input('a', false, twice)
  Object? a;

  @Input('b', false, util.Transforms.upper)
  Object? b;

  @Input('c', false, own)
  Object? c;

  final signal = viewChild<Object?>(Labelled, read: label);
}

@Directive(selector: '[host]')
class HostDir {
  @ContentChild(label)
  Object? content;

  @ContentChildren(Labelled, read: util.Service)
  Object? all;
}
