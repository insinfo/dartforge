import 'package:ngx_next/core.dart';
import 'children.dart';

@Directive(selector: '[unused]')
class Unused {}

@Directive(selector: '[used]')
class Used {
  @Input()
  Object? used;

  @Input()
  Object? other;
}

@Pipe(name: 'late')
class LatePipe {
  Object? transform(Object? v) => v;
}

@Component(
  selector: 'w-card',
  template: '<ng-content select="title, [title]"/><ng-content select=".body"/><ng-content select="b:not(.x)"/><ng-content/>',
)
class Card {}

const list = [Unused, LatePipe];

@Component(selector: 'w-all', imports: [Unused, LatePipe], template: 'x')
class AllUnused {}

@Component(selector: 'w-some', imports: [Used, Unused, LatePipe], template: '<i used></i>')
class SomeUnused {}

@Component(selector: 'w-list', imports: [list, Used], template: 'x')
class OfList {}

@Component(selector: 'w-no', imports: [], template: 'x')
class NoImports {}

@Component(
  selector: 'w-projection',
  imports: [Card],
  template: r'''
    <w-card>
      @if (a) { <title></title> é <b class="body">x</b> } @else if (b) { <title></title><i></i> } @else { <i title></i>{{ b }} }
      @for (x of xs; track x) { <div title class="body"></div><b class="x"></b> } @empty { <title></title> y }
      @switch (a) { @case (1) @case (2) { <title></title> z } @default { @let q = a; <title></title> } }
      @if (a) {
        <title></title>
        {{ q }}
      }
      @if (a) { <title *late="a"></title> <ng-template title></ng-template> }
    </w-card>
    <w-card>@if (a) { <title></title> }</w-card>
  ''',
)
class Projection {
  Object? a, b, q;
  List<int> xs = [];
}

@Component(
  selector: 'w-projection-blanks',
  preserveWhitespaces: true,
  imports: [Card],
  template: '<w-card>@if (a) { <title></title> }</w-card>',
)
class ProjectionBlanks {
  Object? a;
}

@Component(
  selector: 'w-defer',
  template: r'''
    @defer (on immediate; on timer(1s)) { a }
    @defer (on immediate; prefetch on idle) { a }
    @defer (prefetch on timer(2s)) { a }
    @defer (on timer(1s); prefetch on timer(2s)) { a }
    @defer (on timer(2s); prefetch on timer(1s)) { a }
    @defer (on idle; prefetch on idle) { a }
    @defer (when a; prefetch when a) { a }
    @defer (when a; prefetch when b) { a }
    @defer (on hover(x); prefetch on hover(x); prefetch on idle) { a }
    @defer (on hover(x); prefetch on hover(y)) { a }
    @defer (on viewport(x); prefetch on viewport(x)) { a }
    @defer (on viewport({trigger: x, rootMargin: '1px'}); prefetch on viewport({trigger: x, rootMargin: '2px'})) { a }
    @defer (on interaction(x); prefetch on interaction(x)) { a }
    @defer (on immediate; prefetch on immediate) { a }
    <button #x></button><button #y></button>
  ''',
)
class Defer {
  Object? a, b;
}

@Component(
  selector: 'w-attributes',
  imports: [Used],
  template: r'''
    <i ([value])="a = $event" ([used])="run()"></i>
    <i attr.title="x" attr.lang class.on="true" style.color="red" class.off></i>
    <i [attr.width.px]="1" [attr.height.%]="2" [style.width.px]="1"></i>
    <i [style.width]="100" [style.fontSize]="-2" [style.height]="'3.0'" [style.margin]="0" [style.zIndex]="1"
       [style.max-width]="1.5" [style.padding]="'0x10'" [style.top]="+4"></i>
    <i ngSkipHydration="false"></i><i ngSkipHydration></i>
  ''',
)
class Attributes {
  Object? a;
  void run() {}
}

@Component(
  selector: 'w-structural',
  imports: [Used],
  template: r'''
    <i *ngIf="a"></i>
    <i *ngFor="let x of xs"></i>
    <i *ngFor="of xs"></i>
    <i *ngSwitchCase="1"></i>
    <i *ngSwitchDefault></i>
    <i *other="a"></i>
    <i *used="a; let y"></i>
    <i *used></i>
    <i *late="a" [title]="count" (click)="run"></i>
    <ng-template [used]="a"></ng-template>
  ''',
)
class Structural {
  Object? a;
  List<int> xs = [];
  final count = signal(0);
  void run() {}
}

@Component(
  selector: 'w-calls',
  imports: [Used],
  template: r'''
    @let unread = 1;
    @let alias = count;
    @let read = 2;
    {{ read }} {{ alias }} {{ count }} {{ !count }} {{ count.set }} {{ count() }} {{ run }} {{ this.count }} {{ this.run }}
    é 😀 {{ count }} &amp; {{ count }}
    <i (click)="run" (focus)="this.run" (blur)="a ? run : other" (keyup)="run; other()" (input)="() => run()"></i>
    <i [title]="count" [lang]="a ? count : !count" [used]="count" [other]="count" title="{{ count }} {{ run }}" [class.x]="count" [hidden]="(count)"></i>
    @if (count) { a } @else if (!count) { b }
    @if (count; as c) { {{ c }} }
    @if (count(); as c) { {{ c }} }
    @switch (count) { @case (1) { x } }
    @for (x of xs; track other) { {{ x }} @let unreadToo = x; }
    @for (run of xs; track run) { {{ run }} }
    {{ a ?? b && c }} {{ a || b ?? c }} {{ (a ?? b) || c }}
    <ng-template let-count>{{ count }}</ng-template>
    <i #run>{{ run }}</i>
  ''',
)
class Calls {
  Object? a, b, c;
  List<int> xs = [];
  final count = signal(0);
  void run() {}
  void other() {}
}

@Component(selector: 'w-calls-inline', template: '{{ run }}\n\t\u{1F600}\'\{{ run }}' ' {{ run }}')
class Escapes {
  void run() {}
}

@Component(selector: 'w-icu', template: '<i i18n>{n, plural, =0 {{{ n }}} other {{{ run }}}}</i>')
class Icu {
  final n = signal(0);
  void run() {}
}

@Component(selector: 'w-file', templateUrl: 'warnings_probe.html')
class FileTemplate {
  void run() {}
}
