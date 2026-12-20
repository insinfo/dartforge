import 'package:ngx_next/core.dart';

@Component(
  selector: 'arrows-cmp',
  template: r"""
{{ apply((ctx, y) => ctx + y + items.length) }}
@for (item of items; track item) {
  {{ apply((index, count) => index + count + $index * 10 + $count * 100) }}
  {{ apply((is, _x) => is + _x + item) }}
}
<i (click)="apply((injector, context) => injector + context); apply((ngx, first) => [ngx, first])"
  [title]="apply((declaration, instance) => declaration ? instance : null)"></i>
{{ apply((a, b) => apply((class, a) => class + a + b)) }}{{ apply((r, v) => r + v) }}
""",
)
class Arrows {
  final items = [1, 2];
  num apply(num Function(num, num) f) => f(1000, 2000);
}
