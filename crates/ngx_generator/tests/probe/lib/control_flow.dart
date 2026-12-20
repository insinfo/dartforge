import 'package:ngx_next/core.dart';

@Component(
  selector: 'control-flow-probe',
  template: r'''
@if (a) { <b>a</b> }
@if (a; as x) { {{ x }} } @else if (b) { b } @else { <i>none</i> {{ n }} }
@if (user?.name) { {{ user.name }} } @else if (!b) { {{ b }} }
@if (a != null && b) { @if (n > 1) { deep {{ a }} } }
@for (item of items; track item) { <li>{{ item }}</li> } @empty { <li>empty</li> }
@for (item of items; track $index) { {{ $index }}/{{ $count }} {{ $first }} {{ $odd }} }
@for (row of rows; track row.id; let i = $index, e = $even) {
  @for (cell of row.cells; track keyOf(cell, $index)) { <td (click)="pick(row, cell, i)">{{ cell }} {{ e }}</td> }
}
@for (item of items.reversed; track byIndex(i); let i = $index) { x }
@switch (n) { @case (1) { one } @case (2) @case (3) { few {{ n }} } @default { many } }
@switch (n) { @default { only } }
@switch (n) { @case (1) { one } }
@let sum = n + 1;
@let twice = sum * 2;
<p (click)="pick(sum, twice, 0)">{{ sum }} {{ twice }}</p>
@if (n) { @let inner = sum; {{ inner }} }
''',
)
class ControlFlowProbe {
  String? a;
  bool b = false;
  int n = 0;
  dynamic user;
  List<String> items = [];
  List<dynamic> rows = [];
  Object keyOf(Object? c, int i) => i;
  Object byIndex(int i) => i;
  void pick(Object? a, Object? b, int i) {}
}
