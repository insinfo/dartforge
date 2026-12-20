// Classes of both dialects in one library, with generics and inheritance.
import 'package:ngx_next/compat/ngdart/angular.dart' hide Component;
import 'package:ngx_next/compat/ngdart/angular.dart' as ng show Component;
import 'package:ngx_next/core.dart' as v22;

abstract class Base implements OnInit {
  @Input()
  String? name;

  @HostListener('click')
  void tap(Object event) {}

  void inherited(int value) {}

  @override
  void ngOnInit() {}
}

@Directive(selector: '[typed]')
class Typed<T> {
  @Input()
  T? typed;

  @Output()
  Stream<T> get typedChange => throw UnimplementedError();

  @Input()
  bool? on;
}

@ng.Component(
  selector: 'old-one',
  template: r'''
<i [typed]="list" (typedChange)="inherited(1)" on></i>
<i [(typed)]="name" (click)="tap"></i>
<new-one [value]="name" (done)="inherited" #n></new-one> {{ n.value }}
<template [ngIf]="name != null" let-x><b [typed]="x" #t></b></template>
<p [class]="name" [style]="styles" class="a" [innerHtml]="name" (window:resize)="tap($event)">@if text }</p>
''',
  directives: [NgIf, Typed, NewOne],
)
class OldOne extends Base {
  final list = <int>[];
  Map<String, String> styles = {};
}

@v22.Component(
  selector: 'new-one',
  template: r'''
@if (value; as v) { <old-one [name]="v" (click)="go($event)" /> }
<i typed on></i>
''',
  imports: [OldOne, Typed],
)
class NewOne {
  @Input()
  String? value;

  @Output()
  Stream<int> get done => throw UnimplementedError();

  void go(Object? e) {}
}

@ng.Component(selector: 'plain-text', template: 'only <b>text</b> &amp; {one} @two')
class PlainText {}
