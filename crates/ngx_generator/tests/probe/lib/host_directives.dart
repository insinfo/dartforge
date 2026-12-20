import 'package:ngx_next/core.dart';

import 'hosted.dart';
import 'hosted.dart' as h;

@Component(
  selector: 'host-directives',
  imports: [HostedKid, PlainKid, Outer, Second, Inherits, TypedHost],
  template: r'''
    <p outer></p>
    <p outer="a" [outerSize]="n" shown="b" (outerDone)="n = $event" #o="outer">{{ o.outer }}</p>
    <p outer second [outerSize]="n" (outerDone)="f()"><b second></b></p>
    <hosted-kid [some]="n" name="x" [(open)]="open" [size]="1" shout="loud" #k #v="hooked">
      <i outer></i>{{ k.some }} {{ v.value }}
    </hosted-kid>
    <hosted-kid outer second name="y" [size]="2" [shout]="s" [outerSize]="2"></hosted-kid>
    <plain-kid></plain-kid>
    <plain-kid outer></plain-kid>
    <div inherits [two]="n" (sent)="f()"></div>
    <ng-container outer [shown]="s"><em second></em></ng-container>
    <ng-template outer let-x [outerSize]="n">{{ x }}</ng-template>
    <u *outer="s"></u>
    <p typed-host [typedHost]="n" [items]="ns"></p>
    <ng-template typed-host [typedHost]="n" [items]="ns"></ng-template>
  ''',
)
class HostDirectives {
  int n = 0;
  List<int> ns = [];
  String s = '';
  bool open = false;
  @ViewChild(Middle)
  Middle? middle;
  @ViewChildren(Leaf)
  QueryList<Leaf>? leaves;
  @ViewChild('v', read: Hooked)
  Hooked? hooked;
  final kid = viewChild(Hooked);
  void f() {}
}

@Directive(selector: '[own-host]', hostDirectives: [Own, h.Leaf])
class OwnHost {}

@Directive()
class Own {}

/// Applies itself to the elements of its own template.
@Component(
  selector: 'recursive-host',
  imports: [OwnHost],
  template: '@if (more) { <recursive-host own-host/> }',
  hostDirectives: [Own],
)
class RecursiveHost {
  bool more = false;
}
