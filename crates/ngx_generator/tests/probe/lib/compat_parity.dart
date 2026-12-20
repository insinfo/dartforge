import 'package:ngx_next/compat/ngdart/angular.dart';

@Directive(selector: '[cancels]')
class Cancels {
  @HostListener('click')
  bool onClick() => false;

  @HostListener('keyup.esc')
  void onEscape() {}
}

@Component(
  selector: 'parity-events',
  template: r'''
<a (click)="refuse($event)"></a><a (click)="refuse"></a><a cancels (click)="last = $event"></a>
<input (keydown.alt.a)="refuse($event)" (keydown.dot)="last = 1" (keyup.ctrl.shift.tab)="last = 2" (keydown.1)="last = 3">
''',
  directives: [Cancels],
)
class ParityEvents {
  dynamic last;

  bool refuse(Object? event) => false;
}

@Component(
  selector: 'parity-keyframes',
  template: '<i class="a"></i>',
  styles: ['@keyframes spin { to { opacity: 0 } } .a { animation: spin 1s }'],
)
class ParityKeyframes {}

@Directive(selector: '[defaults]')
class Defaults implements OnInit {
  @Input('defaults')
  String? label = 'initial';

  @Input()
  set value(Object? v) {}

  @Input()
  set other(String v) {}

  @override
  void ngOnInit() {}
}

@Component(
  selector: 'parity-inputs',
  template: '''
<i [defaults]="label" [value]="value" [title]="title"></i><b [defaults]="null"></b><u other="o" defaults="a"></u>
<iframe [src]="label"></iframe><a [href]="label"></a><b [innerHTML]="label"></b>
''',
  directives: [Defaults],
)
class ParityInputs {
  String? label;
  Object? value;
  dynamic title;

  @ViewChildren(Defaults)
  List<Defaults>? all;

  @ViewChild('none')
  Object? none = 'initial';
}

@Directive(selector: '[host-values]')
class HostValues {
  @HostBinding('class')
  String classes = 'h';

  @HostBinding('attr.data-kind')
  static const kind = 'static';

  @HostBinding('attr.hidden.if')
  bool hidden = false;
}

@Component(
  selector: 'parity-attributes',
  template: '''
<i class="s" [class]="classes"></i><b class="s" host-values></b>
<u [attr.disabled.if]="on" [attr.readonly.if]="!on" [attr.title]="text"></u>
''',
  directives: [HostValues],
)
class ParityAttributes {
  Object? classes = 'a b';
  bool on = true;
  String text = 'a';
}

@Directive(selector: '[item]')
class Item {
  @Input()
  String? item;
}

@Directive(selector: '[finds]', exportAs: 'finds')
class Finds {
  @ContentChildren(Item)
  List<Item>? all;

  @ContentChildren(Item, descendants: false)
  List<Item>? direct;

  @ContentChild(Item)
  Item? first;

  @ContentChildren('ref')
  List<Object>? refs;

  @ContentChild(Item)
  set firstItem(Item? value) {}
}

@Component(
  selector: 'parity-queries',
  template: '''
<div finds item="own" #ref>
  <b item="1"><i item="1.1"></i></b>
  <span><b item="2"></b></span>
  <b *ngIf="show" item="3"></b>
</div>
<template finds #template="finds" [ngIf]="show"><b item="4"></b></template>
''',
  directives: [NgIf, Item, Finds],
)
class ParityQueries {
  bool show = true;

  @ViewChild(Finds)
  Finds? finds;

  @ViewChild('template')
  Finds? ofTemplate;
}

@Directive(selector: '[pre^=ab]')
class Prefixed {}

@Directive(selector: '[list~=b]:not([end\$=z])')
class Listed {}

@Directive(selector: '[lang|=en][mid*=x]')
class Dashed {}

@Directive(selector: '[first]')
class First implements OnInit {
  @override
  void ngOnInit() {}
}

@Component(
  selector: 'parity-slots',
  template: '<header><ng-content select="[h]"></ng-content></header><ng-content></ng-content>',
)
class ParitySlots implements OnInit {
  @override
  void ngOnInit() {}
}

@Directive(selector: '[last]')
class Last implements OnInit {
  @override
  void ngOnInit() {}
}

@Component(
  selector: 'parity-matching',
  template: '''
<i pre="abc"></i><i pre="b"></i><i list="a b"></i><i list="b" end="xyz"></i><i list="ab"></i><i lang="en-US" mid="axb"></i>
<parity-slots last first>a<ng-container><b h>h</b><ng-container><i>i</i><u h>u</u></ng-container></ng-container></parity-slots>
''',
  directives: [Prefixed, Listed, Dashed, First, ParitySlots, Last],
)
class ParityMatching {}

@Pipe('shared')
class SharedPipe {
  Object? transform(Object? value, [Object? other]) => '$value$other';
}

@Pipe('changing', pure: false)
class ChangingPipe {
  Object? transform(Object? value) => value;
}

@Component(
  selector: 'parity-pipes',
  template: r'''
{{ $pipe.shared(1) }}{{ $pipe.shared(1, 2) }}{{ $pipe.changing(1) }}<i *ngIf="show">{{ $pipe.shared(3) }}{{ $pipe.changing(2) }}</i>
''',
  directives: [NgIf],
  pipes: [SharedPipe, ChangingPipe],
)
class ParityPipes {
  bool show = true;
}

const letters = MultiToken<String>('letters');
const letter = OpaqueToken<String>('letter');

@Component(
  selector: 'parity-providers',
  template: '<ng-content></ng-content>',
  providers: [ValueProvider.forToken(letter, 'a'), ValueProvider.forToken(letters, 'a')],
  viewProviders: [ValueProvider.forToken(letter, 'b'), ValueProvider.forToken(letters, 'b')],
)
class ParityProviders {}
