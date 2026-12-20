import 'dart:core' as core;
import 'dart:core';

import 'package:ngx_next/core.dart';

@Directive()
class NamesBase {
  @Input(null, false, core.Uri.encodeComponent)
  String? name;
}
