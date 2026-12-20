import 'package:ngx_next/core.dart';

String upper(String value) => value.toUpperCase();

class Parsers {
  static int parse(Object? value) => 0;
}

@Directive(selector: '[upper]')
class Upper implements OnChanges {
  @Input('upper', false, upper)
  String value = '';

  @Input(null, false, booleanAttribute)
  bool disabled = false;

  @Input(null, false, Parsers.parse)
  set size(int value) {}

  int get size => 0;

  @override
  void ngOnChanges(SimpleChanges changes) {}
}

@Directive(selector: '[transforms]', exportAs: 'transforms')
class Transforms {
  @Input('parsed', true, Parsers.parse)
  late int number;

  @Input(null, false, Parsers.parse)
  set only(int value) {}

  final signal = input.withTransform<int, Object?>(0, transform: Parsers.parse);
}

/// Inherits an input with a transform.
@Directive(selector: '[inherits-transforms]')
class InheritsTransforms extends Transforms {
  @Input(null, false, upper)
  String other = '';
}
