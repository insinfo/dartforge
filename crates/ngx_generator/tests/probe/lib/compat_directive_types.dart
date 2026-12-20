import 'package:ngx_next/compat/ngdart/angular.dart';
import 'package:ngx_next/compat/ngdart/angular.dart' as ng;

@Component(selector: 'generic', template: '{{ type }}')
class Generic<T> {
  Type get type => T;
}

@Component(selector: 'pair', template: '<ng-content></ng-content>')
class Pair<A, B extends Object> {
  @Input()
  A? value;
}

@Directive(selector: '[mark]', exportAs: 'mark')
class Mark<T extends num> {
  Type get type => T;
}

@Component(selector: 'sorted', template: '')
class Sorted<T extends Comparable<T>> {
  @Input()
  T? value;
}

@Component(
  selector: 'flow',
  template: '''
<generic #plain></generic>
<generic *ngIf="true" #nested></generic>
<generic #named></generic>
''',
  directives: [Generic, NgIf],
  directiveTypes: [
    Typed<Generic>.of([#T]),
    Typed<Generic>.of([
      Typed<Map>.of([
        String,
        Typed<List>.of([#T]),
      ]),
    ], on: 'named'),
  ],
)
class Flow<T> {}

const here = [Typed<Generic<int>>(), Typed<Generic>()];

@Component(
  selector: 'typed-host',
  template: '''
<generic #first></generic>
<generic #indexed></generic>
<pair #pair [value]="1"></pair>
<p mark #mark="mark"></p>
<flow #flow></flow><sorted></sorted><sorted value="a"></sorted>
''',
  directives: [Generic, Pair, Mark, Flow, Sorted],
  directiveTypes: [
    Typed<Generic<String>>(),
    Typed<Generic<bool>>(),
    Typed<Generic<int>>(on: 'indexed'),
    ng.Typed<Pair<num, List<int>>>(),
    Typed<Mark<double>>(),
    Typed<Flow<DateTime>>(),
  ],
)
class TypedHost {}

@Component(
  selector: 'untyped-host',
  template: '<generic #first></generic><pair #pair [value]="1"></pair><sorted [value]="2"></sorted>{{ pair.value }}',
  directives: [Generic, Pair, Sorted],
)
class UntypedHost {}

@Component(selector: 'listed-host', template: '<generic></generic>', directives: [Generic], directiveTypes: here)
class ListedHost {}
