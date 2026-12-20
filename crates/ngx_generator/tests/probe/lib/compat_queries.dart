// Queries of the AngularDart dialect, some read as DOM elements.
import 'package:ngx_next/compat/ngdart/angular.dart';
import 'package:web/web.dart' as web;

@Directive(selector: '[mark]')
class Mark {}

@Component(selector: 'query-reader', template: '<ng-content></ng-content>')
class QueryReader {
  @ContentChild(Mark)
  Mark? first;

  @ContentChildren(Mark)
  List<Mark>? all;

  @ContentChildren(Mark, descendants: false)
  set direct(List<Mark> value) {}

  @ContentChild('named')
  web.HTMLElement? element;
}

@Component(
  selector: 'compat-queries',
  template: '''
<div #box><template [ngIf]="show"><i #nested mark></i></template></div>
<b #bold mark></b> <b #bold></b>
<query-reader #reader><u mark #named></u><u *ngIf="show" mark></u></query-reader>
<query-reader><u mark></u></query-reader>
<template #tpl let-x><input #field> {{ field.value }} {{ x }}</template>
<p (click)="go(box, reader, tpl)"></p>
''',
  directives: [NgIf, Mark, QueryReader],
)
class CompatQueries {
  bool show = true;

  @ViewChild('box')
  web.HTMLDivElement? box;

  @ViewChild('nested')
  web.HTMLElement? nested;

  @ViewChildren('bold')
  List<web.HTMLElement>? bolds;

  @ViewChildren('bold')
  List<ElementRef> refs = [];

  @ViewChildren(Mark)
  Iterable<Mark>? marks;

  @ViewChildren(QueryReader)
  set readers(List<QueryReader> value) {}

  @ViewChild(QueryReader)
  QueryReader? reader;

  @ViewChild('reader', read: ElementRef)
  ElementRef? readerElement;

  @ViewChild('tpl')
  TemplateRef? tpl;

  @ViewChild('bold', read: ViewContainerRef)
  ViewContainerRef? container;

  void go(Object? a, Object? b, Object? c) {}
}
