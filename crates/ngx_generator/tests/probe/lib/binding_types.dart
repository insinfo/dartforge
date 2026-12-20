import 'package:ngx_next/core.dart';
import 'binding_types_base.dart';

@Directive(selector: '[same]')
class Same {
  @Input()
  List<int>? list;
}

@Component(
  selector: 'binding-types',
  template: r"""
<typed-cmp [list]="[]" [map]="{}" [spread]="{...none}" [builder]="(x) => '$' + x" [signal]="[]" [generic]="[1]" [any]="{}"
  [dyn]="[]" [hidden]="[]" [setter]="{a: [1], b: items}" [converted]="[1]" [(both)]="names" [known]="[1]"
  [elsewhere]="[(x) => x]"/>
<required-cmp [changed]="{}"/><typed-cmp same [list]="([1, offset])" [map]="{a: offset, ...none}"/>
<i [own]="[1]" [plainMap]="{}"></i><i [own]="items" [plainMap]="{a: title}"></i>
<typed-cmp [any]="[...items, 1]" [dyn]="{...entries, k: title}"/><typed-cmp [any]="[...[1, 2], ...items]"/>
<typed-cmp [any]="{f: (x) => x}" [dyn]="(x) => x + offset"/><typed-cmp [any]="[(x) => x, (y) => [y, ...items]]"/>
@for (item of items; track $index) { <typed-cmp [builder]="(x) => x + item + $index"/> }
@let l = [1, ...items]; @let f = (a) => a + offset; {{ f(1) }}{{ l }}
<i (click)="pick([1, ...items]); pick((x) => [x])"></i>
""",
  imports: [Required, Typed, Own, Same],
)
class BindingTypes {
  List<int> items = [5];
  List<String> names = [];
  Map<String, Object?> entries = {'j': 1};
  Map<String, int> none = {};
  String title = 't';
  int offset = 10;
  void pick(Object? v) {}
}
