import 'package:ngx_next/core.dart';

@Component(
  selector: 'bindings-probe',
  template: r'''
<p>{{ name }} and {{ count + 1 }}{{ flag ? 'yes' : "no" }}</p>
<p>{{ user?.address?.city ?? 'none' }} {{ list[0] }} {{ map['k'] }} {{ user!.name }}</p>
<p>{{ !flag && count > 2 || name == 'x' }} {{ -count }} {{ +count }} {{ typeof name }}</p>
<p>{{ describe(name, [1, count], {a: count, 'b-c': [name]}) }} {{ [1, 2] }} {{ {a: 1} }}</p>
<p>{{ `hello ${name}!` }} {{ count % 2 === 0 }} {{ count !== 1 }} {{ 1.50 }} {{ 2 ** 3 }}</p>
<a [href]="url" [attr.aria-label]="name" [attr.xlink:href]="url" title="t {{ name }} u">link</a>
<div [innerHTML]="html" [class]="classes" [class.on]="flag" class="fixed" [style]="styles" style="top: 0"
  [style.color]="color" [style.width.px]="count" [style.--size]="count"></div>
<div [class.a-b]="count" [style.height.%]="count" [id]="name"></div>
<iframe [src]="url" [attr.width]="count"></iframe>
<input [value]="name" [readonly]="flag" bind-title="name" on-click="go()">
<label [for]="name" [tabindex]="count"></label>
''',
)
class BindingsProbe {
  String name = '';
  int count = 0;
  bool flag = false;
  dynamic user;
  List<int> list = [];
  Map<String, int> map = {};
  String url = '', html = '', color = '';
  Object? classes, styles;
  String describe(Object a, Object b, Object c) => '';
  void go() {}
}
