import 'package:ngx_next/core.dart';

const label = InjectionToken('label');

@Directive(selector: '[labelled]')
class Labelled {}
