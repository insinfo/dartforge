import 'package:ngx_next/core.dart';

const prefix = 'fx';
const card = '$prefix-card';
const click = 'click';
const url = 'file_probe.html';

abstract final class Names {
  static const item = prefix + '-' 'item';
  static const title = 'cardTitle';
}

@Directive(selector: '[marked]', host: {Marked.attribute: 'yes', '(${click}.once)': 'go()'})
class Marked {
  static const attribute = 'data-marked';
  void go() {}
}

const composed = [Marked];
const styles = ['b { color: red }'];
