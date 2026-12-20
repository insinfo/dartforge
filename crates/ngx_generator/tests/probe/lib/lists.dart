import 'package:ngx_next/core.dart' as ng;

import 'pipes.dart' as p;
import 'directives.dart';

const shared = [Mark, p.UpperPipe];

typedef Marked = Mark;

@ng.Component(
  selector: 'lists-probe',
  imports: [shared, ...shared, Marked, p.LivePipe],
  template: "<p mark>{{ 'x' | upper | live }}</p>",
)
class ListsProbe {}
