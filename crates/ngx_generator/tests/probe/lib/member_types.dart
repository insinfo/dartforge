import 'package:ngx_next/core.dart';
import 'member_types_base.dart';

@Directive(selector: '[b]')
class B {
  @Input()
  Object? b;
  @Output()
  final bChange = EventEmitter<Object?>();
}

@Component(
  selector: 'member-types',
  imports: [B],
  template: r"""
<i [(b)]="inherited"></i><i [(b)]="plain"></i><i [(b)]="this.own"></i><i [(b)]="this.plain"></i><i [(b)]="untyped"></i>
<i [(b)]="mixed"></i><i [(b)]="writeOnly"></i><i [(b)]="getterOnly"></i><i [(b)]="this.getterOnly"></i>
<i [(b)]="state.count"></i><i [(b)]="state.getter"></i><i [(b)]="state.made"></i><i [(b)]="state.unknown"></i>
<i [(b)]="state.todo.done"></i><i [(b)]="state.todo.raw"></i><i [(b)]="state.todo.assigned"></i>
<i [(b)]="state.todo.fixed"></i><i [(b)]="state.todo.computedOnly"></i>
<i [(b)]="state.current().done"></i><i [(b)]="state.byName['a']!.typed"></i><i [(b)]="state.list()[0].typed"></i>
<i [(b)]="state.maybe!.raw"></i><i [(b)]="(state.todos[0]).raw"></i><i [(b)]="state.byName['a']"></i>
@for (todo of state.todos; track todo) {
  @let same = todo;
  <i [(b)]="todo.done"></i><i [(b)]="same.raw"></i><i [(b)]="same.typed"></i>
}
@for (todo of state.list(); track todo) { <i [(b)]="todo.typed"></i> }
@if (state.current(); as current) { <i [(b)]="current.typed"></i> }
<i [b]="pick"></i><i [b]="state.list"></i><i [b]="localMethod"></i><i (click)="pick(1)"></i>
""",
)
class MemberTypes extends Base with Mixed {
  final own = signal(11);
  final state = State();
  int get getterOnly => 1;
  void localMethod() {}
}
