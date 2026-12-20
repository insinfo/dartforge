import 'package:ngx_next/core.dart' as ng;

@ng.Component(selector: 'prefixed-cmp', template: '{{ a() }} {{ b() }}<i #z></i>')
class Prefixed {
  final a = ng.input(0);
  final b = ng.model<int>(1);
  final c = ng.input.required<int>();
  final plain = ng.output<int>();
  @ng.Output()
  final legacy = ng.EventEmitter<int>();
  final z = ng.viewChild<Object?>('z');
  final content = ng.contentChildren<Object?>('q');

  @ng.HostListener('click')
  void change() {}
}

@ng.Component(
  selector: 'prefixed-root',
  template: r"""<prefixed-cmp [a]="5" [c]="0" [(b)]="own" (plain)="log($event)" (legacy)="log($event)"><u #q></u></prefixed-cmp>""",
  imports: [Prefixed],
)
class PrefixedRoot {
  final own = ng.signal(11);
  void log(Object? event) {}
}
