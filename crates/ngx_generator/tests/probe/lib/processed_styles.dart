import 'package:ngx_next/core.dart';

@Component(
  selector: 'nested-styles',
  template: '',
  styles: ['.parent { color: red; .nested { color: green } &:hover { color: blue } }'],
)
class NestedStyles {}

@Component(selector: 'prefixed-styles', template: '', styles: ['b { user-select: none }'])
class PrefixedStyles {}

@Component(
  selector: 'gradient-styles',
  template: '',
  styles: ['b { background: linear-gradient(in oklch longer hue, #123, 30%, rgb(1 2 3 / 50%) 80%) }'],
)
class GradientStyles {}

@Component(selector: 'importing-styles', template: '', styles: ['@import "files/imported.css";'])
class ImportingStyles {}

@Component(selector: 'conditional-styles', template: '', styleUrl: 'files/conditional.css')
class ConditionalStyles {}

@Component(
  selector: 'data-styles',
  template: '',
  styles: ['@import "data:text/css,i%20%7B%20top:%200%20%7D" layer(d) print; @import "data:text/css;base64,YntsZWZ0OjB9";'],
)
class DataStyles {}

@Component(selector: 'broken-styles', template: '', styles: ['b { background: url(a b) }'])
class BrokenStyles {}
