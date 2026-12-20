import 'package:ngx_next/core.dart';

import 'transforms.dart';

const token = InjectionToken('token');

@Directive(host: {'class': 'leaf', '[title]': 'title'}, providers: [Provider(token, useValue: 'leaf')])
class Leaf {
  String title = '';
}

@Directive(hostDirectives: [Leaf])
class Middle implements OnInit {
  @Input()
  int size = 0;
  @Input('shown')
  String? label;
  @Output()
  final done = EventEmitter<int>();

  @override
  void ngOnInit() {}
}

/// Reaches [Leaf] twice and exposes [Middle] under other names.
@Directive(
  selector: '[outer]',
  exportAs: 'outer',
  hostDirectives: [
    HostDirective(Middle, inputs: ['size: outerSize', 'shown'], outputs: ['done: outerDone']),
    Leaf,
  ],
)
class Outer {
  @Input()
  String outer = '';
}

@Directive(
  selector: '[second]',
  hostDirectives: [
    HostDirective(Middle, inputs: ['size: outerSize'], outputs: ['done: outerDone']),
  ],
)
class Second {}

@Directive(exportAs: 'hooked')
class Hooked implements OnChanges, DoCheck, AfterContentInit {
  @Input()
  Object? value;
  @Input(null, true)
  late String name;
  final open = model<bool>(false);
  final size = input.required<int>();
  final Leaf leaf;
  @ContentChildren(Leaf)
  QueryList<Leaf>? leaves;

  Hooked(this.leaf);

  @override
  void ngOnChanges(SimpleChanges changes) {}

  @override
  void ngDoCheck() {}

  @override
  void ngAfterContentInit() {}
}

@Component(
  selector: 'hosted-kid',
  exportAs: 'hosted',
  template: '<ng-content/>',
  hostDirectives: [
    Leaf,
    HostDirective(Hooked, inputs: ['value: some', 'name', 'open', 'size'], outputs: ['openChange']),
    HostDirective(Upper, inputs: ['upper: shout']),
  ],
  providers: [Provider(token, useValue: 'kid')],
)
class HostedKid implements OnChanges, AfterViewInit {
  @Input()
  Object? some;

  @override
  void ngOnChanges(SimpleChanges changes) {}

  @override
  void ngAfterViewInit() {}
}

@Component(selector: 'plain-kid', template: '', hostDirectives: [Middle])
class PlainKid {}

/// Applies only as a base class or a host directive.
@Directive(hostDirectives: [Leaf], host: {'data-base': 'base', '(click)': 'onClick()'}, inputs: ['first: one'], outputs: ['sent'])
class Base {
  Object? first;
  final sent = EventEmitter<int>();
  void onClick() {}
}

@Directive(selector: '[inherits]', inputs: ['first: two'], hostDirectives: [Middle])
class Inherits extends Base {}

@Directive(hostDirectives: [])
class NoHosts {}

@Directive(selector: '[typed]')
class Typed<T> {
  @Input()
  T? typed;
  @Input()
  List<T>? items;
  static bool ngTemplateGuard_typed(Typed<Object?> d, Object? v) => true;
}

@Directive(
  selector: '[typed-host]',
  hostDirectives: [
    HostDirective(Typed, inputs: ['typed: typedHost', 'items']),
  ],
)
class TypedHost {}
