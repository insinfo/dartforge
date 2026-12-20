import 'package:ngx_next/core.dart';

@Directive(selector: '[when]')
class When {
  When(this.template, this.container);
  final TemplateRef<Object> template;
  final ViewContainerRef container;

  static const String ngTemplateGuard_when = 'binding';

  @Input()
  set when(Object? value) {}

  @Input()
  set whenElse(TemplateRef<Object>? value) {}
}

class EachContext<T> {
  EachContext(this.$implicit, this.index);
  T? $implicit;
  int index;
}

@Directive(selector: '[each][eachOf]')
class Each<T> {
  @Input()
  Iterable<T>? eachOf;

  static EachContext<T> ngTemplateContextGuard<T>(Each<T> directive, Object? context) => context as EachContext<T>;
}

@Component(
  selector: 'structural-probe',
  imports: [When, Each],
  template: r'''
<p *when="user">{{ user.name }}</p>
<p *when="user; else other" class="c" [title]="name" (click)="go()">x</p>
<ng-template #other>other {{ name }}</ng-template>
<li *each="let item of items; let i = index" #row>{{ i }} {{ item.length }} {{ row }}</li>
<ng-template each let-item [eachOf]="items" let-n="index"><b>{{ item }} {{ n }}</b></ng-template>
<ng-container *when="name"><i>{{ name }}</i></ng-container>
<ng-template let-a let-b="odd-name">{{ a }} {{ b }}</ng-template>
<ng-template [when]="name">plain</ng-template>
<div *when="name"><span *each="let x of items">{{ x }} {{ name }}</span></div>
''',
)
class StructuralProbe {
  dynamic user;
  String name = '';
  List<String> items = [];
  void go() {}
}
