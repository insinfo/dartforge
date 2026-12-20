// Templates of the AngularDart dialect.
import 'package:ngx_next/compat/ngdart/angular.dart';

String shout(String s, {String suffix = '!'}) => '$s$suffix';

const greeting = 'hi';

enum Mood { good, bad }

@Directive(selector: '[sink]', exportAs: 'sink')
class Sink implements AfterChanges, OnDestroy {
  @Input()
  set sink(Object? value) {}

  @Input()
  bool disabled = false;

  @Input('other')
  bool? alias;

  @Input()
  String? label;

  @Output()
  Stream<String> get changed => throw UnimplementedError();

  @HostBinding('class.on')
  bool on = false;

  @HostBinding('attr.title')
  String? title;

  @HostListener('click')
  void onClick(Object? event) {}

  @HostListener('keydown', [r'$event', r'$event.target'])
  void onKey(Object? event, Object? target) {}

  @HostListener('focus')
  void onFocus() {}

  @override
  void ngAfterChanges() {}

  @override
  void ngOnDestroy() {}
}

@Component(selector: 'panel', template: '<ng-content select="h1"></ng-content> <b>x</b> <ng-content></ng-content>')
class Panel {
  @Output()
  Stream<int> get picked => throw UnimplementedError();

  @Input()
  int? size;
}

@Component(
  selector: 'compat-templates',
  template: r'''
<h1>  {{ title }}  and
  more </h1>
<p>a <b>b</b> <i>c</i>
   d</p>  <span> e </span>
<template ngFor let-item [ngForOf]="items" let-i="index">
  <li [sink]="item" [label]="field">{{ i }}: {{ item }}</li>
</template>
<div *ngFor="let x of items; let last = last"> <em *ngIf="last">{{ $pipe.uppercase(x) }}</em> </div>
<p>{{ $pipe.join(items, '-', 2) | uppercase }} {{ join('a', 'b', sep: '-', ) }} {{ this.title }}</p>
<p>{{ label }} {{ CompatTemplates.label }} {{ shout(greeting, suffix: '?') }} {{ Mood.good }} {{ describe() }}</p>
<p>@if (ready) { text } {a, b}</p>
<i [sink]="title" [label]="'x'" [other]="flag" disabled></i>
<i [label]="getter" [sink]="1 + 2" [disabled]="Mood.good == mood" other></i>
<i sink="text {{ greeting }}" label="{{ title }} {{ field }}" disabled="" other="true"></i>
<button (click)="save" (keydown.enter)="save()" (blur)="onEvent" (focus)="onTyped" (input)="set($event)" (mouseup)="title = $event.target.value; save()">go</button>
<i sink (changed)="onText" #s="sink" (click)="onEvent($event)">{{ s.label }}</i>
<panel (picked)="onNumber($event)" [size]="items.length"><h1>head</h1> <p>tail</p> </panel>
<panel (picked)="onNumber"></panel>
<input #field1 [value]="title"> <svg #drawing><circle #dot r="1"/></svg> <em #custom></em> <template #tpl><b>t</b></template>
<p (click)="use(field1, drawing, dot, custom, tpl)">{{ field1.value }}</p>
<div @preserveWhitespace> <b> x </b>
 <i>y</i> </div>
<pre>  a
  <b>  c </b> </pre>
<textarea>  t  </textarea>
a&ngsp;<p>z</p>&nbsp;
<ng-container *ngIf="ready as r">{{ r }}</ng-container>
<div [class.a]="ready" [style.width.px]="width" [attr.title]="title" class="k" style="color: red"></div>
''',
  directives: [coreDirectives, Sink, Panel],
  pipes: [commonPipes],
  exports: [shout, greeting, Mood],
  styles: ['h1 { color: red } :host { display: block }'],
)
class CompatTemplates {
  static const label = 'static';
  static String describe() => 'd';

  String title = 'ngx';
  final String field = 'f';
  final items = ['a', 'b'];
  bool ready = true;
  bool? flag;
  int width = 1;
  Mood mood = Mood.good;
  String get getter => 'g';

  String join(String a, String b, {String sep = ','}) => '$a$sep$b';
  void save() {}
  void set(Object? v) {}
  void use(Object? a, Object? b, Object? c, Object? d, Object? e) {}
  void onEvent(dynamic event) {}
  void onTyped(String event) {}
  void onText(String text) {}
  void onNumber(int n, [String? more]) {}
}

@Component(
  selector: 'compat-kept',
  template: '<div>\n  <p>x</p> <b> y </b>\n</div>',
  preserveWhitespace: true,
  encapsulation: ViewEncapsulation.none,
  changeDetection: ChangeDetectionStrategy.onPush,
)
class CompatKept<T> {
  @Input()
  T? value;
}
