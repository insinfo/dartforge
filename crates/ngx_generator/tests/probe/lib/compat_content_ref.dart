import 'package:ngx_next/compat/ngdart/angular.dart';

@Directive(selector: '[when]')
class When {
  @Input()
  Object? when;
  When(TemplateRef template);
}

@Component(
  selector: 'card',
  template: '''
<header><ng-content select="h1" #title></ng-content></header>
<ng-content #body></ng-content>
<p *when="!body.hasContent">empty{{ title.hasContent ? ', titled' : '' }}<ng-content select="b" #inner #other></ng-content></p>
<template #tpl let-x>{{ x }}</template><i [title]="tpl"></i>
''',
  directives: [When],
)
class Card {
  @ViewChild('body')
  NgContentRef? body;
  @ViewChild(NgContentRef)
  NgContentRef? first;
  @ViewChildren(NgContentRef)
  List<NgContentRef>? all;
  @ViewChild('inner', read: NgContentRef)
  NgContentRef? inner;
  @ViewChild('title', read: ElementRef)
  ElementRef? title;
  @ViewChild('tpl')
  TemplateRef? tpl;
}

@Component(selector: 'plain', template: '<ng-content></ng-content>')
class Plain {
  @ViewChild(NgContentRef)
  NgContentRef? ref;
}

@Component(selector: 'forward', template: '<card><ng-content #in></ng-content></card>', directives: [Card])
class Forward {}
