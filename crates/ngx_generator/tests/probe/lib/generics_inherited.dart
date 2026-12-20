import 'package:ngx_next/core.dart';
import 'generics_base.dart';
import 'generics_types.dart' show Service;
import 'generics_types.dart' as t show Box;

@Component(selector: 'injected-cmp', template: '{{ service.name }} {{ missing }}')
class InjectedCmp extends Middle<Service> {
  InjectedCmp(super.service, {super.missing});
}

@Component(selector: 'named-cmp', template: '{{ service?.name }} {{ missing }}')
class NamedCmp extends Named {
  NamedCmp(super.service, super.missing) : super.named();
}

@Component(selector: 'lists-cmp', template: '{{ describe() }}')
class ListsCmp<T> extends Lists<T> {
  @Input()
  T? own;
  String describe() => '';
}

@Component(selector: 'redeclared-cmp', template: '<i #b></i>{{ sig() }} {{ both() }} {{ first }} {{ second }}')
class RedeclaredCmp extends Redeclared {
  @override
  final sig = input(2);
  @override
  final both = model(2);
  @override
  final event = output<int>();
  @override
  final query = viewChild<Object?>('b');
  @Input('alias')
  String? second;
}

@Component(selector: 'sorted-cmp', template: '@for (item of sorted; track item) {{{ item }}}{{ describe() }}')
class Sorted<T extends Comparable<T>, U> {
  @Input()
  List<T> items = [];
  @Input()
  U? other;
  List<T> get sorted => items;
  String describe() => '';
}

@Directive(selector: '[largest]', host: {'[title]': 'title'})
class Largest<T extends Comparable<T>> {
  @Input()
  T? largest;
  String get title => '';
}

@Component(
  selector: 'generics-root',
  template: r"""
<injected-cmp/>|<named-cmp/>|<lists-cmp [value]="list" [box]="box" [sig]="list" [own]="1"/>|<lists-cmp [box]="box"/>|
<redeclared-cmp [sig]="3" [(both)]="four" alias="x" (event)="four = $event"/>
<sorted-cmp [items]="names"/>|<sorted-cmp [other]="1"/>|<sorted-cmp/><p [largest]="name"></p><p largest="b"></p>
""",
  imports: [InjectedCmp, NamedCmp, ListsCmp, RedeclaredCmp, Sorted, Largest],
)
class GenericsRoot {
  final List<int> list = [1];
  final box = t.Box<List<int>>([2]);
  int four = 4;
  final names = ['b', 'a'];
  final name = 'n';
}
