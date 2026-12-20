import 'package:ngx_next/core.dart';

@Component(selector: 'pick-list', template: '@for (o of options; track o) { {{ o }} }', exportAs: 'list')
class PickList<T extends Object> {
  @Input()
  List<T> options = [];

  @Input()
  T? selected;

  @Output()
  final picked = EventEmitter<T>();
}

@Directive(selector: '[typed]')
class Typed<K, V> {
  final typed = input.required<Map<K, V>>();
}

@Component(
  selector: 'generics-probe',
  imports: [PickList, Typed],
  template: r'''
<pick-list #l="list" [options]="names" [selected]="names.first" (picked)="name = $event"></pick-list>
<pick-list [options]="l.options"></pick-list>
<pick-list></pick-list>
<p [typed]="{a: 1}"></p>
@for (n of names; track n) { <pick-list [options]="[n]" [selected]="n"></pick-list> }
''',
)
class GenericsProbe<T> {
  List<String> names = [];
  String name = '';
}
