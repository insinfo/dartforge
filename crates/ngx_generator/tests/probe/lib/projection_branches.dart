import 'package:ngx_next/core.dart';

@Component(
  selector: 'slots',
  template: '<ng-content select="b" /><ng-content select="[i]">fallback</ng-content><ng-content />',
)
class Slots {}

@Component(
  selector: 'projection-branches',
  imports: [Slots],
  template: r'''
    <slots>@if (n) { <b>1</b> } @else if (m) { <p i>2</p> } @else { <u>3</u> }</slots>
    <slots>@switch (n) { @case (1) { <b>c</b> } @default { <p i>d</p> } }</slots>
    <slots>@for (x of xs; track x) { <b>{{ x }}</b> } @empty { <p i>none</p> }</slots>
    <slots><ng-container ngProjectAs="b">as b</ng-container><svg ngProjectAs="[i]"></svg></slots>
  ''',
)
class ProjectionBranches {
  int n = 0;
  int m = 0;
  List<int> xs = [];
}
