import 'package:ngx_next/core.dart';
import 'inherited_state.dart';
import 'inherited_state.dart' as base;

@Component(selector: 'two-way', template: '')
class TwoWay {
  final value = model<Object?>(null);
}

@Component(selector: 'two-way-generic', template: '')
class TwoWayGeneric<T> {
  final value = model<T?>(null);
}

@Component(selector: 'read-size', template: '')
class ReadSize with Reader {
  @override
  @Input()
  set size(int value) => super.size = value;

  @Input()
  set only(int value) {}
}

@Component(selector: 'read-inherited', template: '')
class ReadInherited extends ReadSize {
  @override
  set only(int value) {}
}

@Component(selector: 'transformed', template: '')
class Transformed {
  static int total(Map<String, num> values) => values.length;

  static int anything(Object? values) => 0;

  static int untyped(values) => 0;

  @Input('apply', false, describe)
  String apply = '';

  @Input('prefixed', false, base.describe)
  String prefixed = '';

  @Input('sum', false, Transformed.total)
  int sum = 0;

  @Input('any', false, Transformed.anything)
  int any = 0;

  @Input('untyped', false, Transformed.untyped)
  int other = 0;

  @Input('generic', false, generic)
  Object? same;
}

class ItemContext<T> extends BaseContext<T> {
  // Not marked, unlike the declaration it overrides.
  @override
  T? other;
}

@Directive(selector: '[item]')
class Item<T> {
  final item = input.required<T?>();
  static ItemContext<T> ngTemplateContextGuard<T>(Item<T> dir, Object? ctx) => ctx as ItemContext<T>;
}

@Component(
  selector: 'inherited-state',
  template: r"""
<two-way [(value)]="count"/><two-way [(value)]="plain"/><two-way [(value)]="nullable"/>
<two-way [(value)]="generic"/><two-way [(value)]="maybe"/><two-way [(value)]="alias"/>
<two-way [(value)]="own"/><two-way [(value)]="top"/><two-way [(value)]="anything"/>
<two-way [(value)]="this.count"/><two-way [(value)]="this.plain"/>
<two-way [(value)]="person.address.city"/><two-way [(value)]="person.address.zip"/>
<two-way [(value)]="person.address.maybe"/><two-way [(value)]="person.other!.city"/>
<two-way [(value)]="person.all[0].city"/><two-way [(value)]="person.all[0].zip"/>
<two-way-generic [(value)]="count"/><two-way-generic [(value)]="plain"/><two-way-generic [(value)]="maybe"/>
@for (a of person.all; track a) {<two-way [(value)]="a.city"/><two-way-generic [(value)]="a.zip"/>}
<transformed [apply]="(value) => value + 1" [prefixed]="(value) => -value" [sum]="{a: count()}"/>
<transformed [any]="{a: 1}" [untyped]="[1]" [generic]="[plain]"/>
<p *item="plain; item as item; other as other; computed as computed">{{ item }}{{ other }}{{ computed }}</p>
""",
  imports: [TwoWay, TwoWayGeneric, Item, Transformed],
)
class InheritedState extends State<int> {
  WritableSignal<int>? own;
  final person = Person();
}
