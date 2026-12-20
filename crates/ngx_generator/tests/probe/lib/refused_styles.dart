import 'package:ngx_next/core.dart';

@Component(
  selector: 'nested-styles',
  template: '',
  styles: ['.parent { color: red; .nested { color: green } &:hover { color: blue } }'],
)
class NestedStyles {}

@Component(selector: 'prefixed-styles', template: '', styles: ['b { user-select: none }'])
class PrefixedStyles {}

@Component(selector: 'importing-styles', template: '', styles: ['@import "files/imported.css";'])
class ImportingStyles {}

@Component(selector: 'broken-styles', template: '', styles: ['b { background: url(a b) }'])
class BrokenStyles {}
