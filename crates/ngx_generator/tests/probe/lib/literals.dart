import 'package:ngx_next/core.dart';

@Component(
  selector: 'literals',
  template: r'''
    <p [id]="[]" [title]="[1, n]" [lang]="[[1], n]"></p>
    <p [id]="{}" [title]="{x: 1}" [lang]="{x: {y: 1}, z: n}"></p>
    <p [title]="[...xs]" [lang]="[...xs, 1]"></p>
    <p [id]="g((q) => [1])" [title]="g((q) => [1, n, {a: [2]}])"></p>
    @let z = [1]; @let y = {a: n, b: [1, 2]}; {{ z }}{{ y }}
    @if ([1]) { a }
    @for (x of [1, 2]; track x) { a }
    {{ $safeNavigationMigration(d?.b) }}
    <button (click)="g([1]); g({a: n})"></button>
    @if (n) { <i (click)="g(late)"></i>@let late = n + 1; {{ late }} }
  ''',
)
class Literals {
  int n = 0;
  List<int> xs = [];
  dynamic d;
  Object? g([Object? x]) => x;
}
