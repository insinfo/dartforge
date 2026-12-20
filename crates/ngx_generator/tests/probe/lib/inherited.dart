import 'package:ngx_next/core.dart' hide label;
import 'inherited_base.dart' hide own;
import 'inherited_token.dart' show Labelled;
import 'inherited_other.dart';
// The prefix stands for another library than in the superclass.
import 'inherited_other.dart' as util;

@Component(
  selector: 'sub-cmp',
  template: '<i labelled #el></i>{{ a }} {{ b }} {{ c }} {{ d }}',
  imports: [Labelled],
)
class Sub extends Base with Queries {
  Sub(super.service, super.other, super.more);

  @Input('d', false, twice)
  Object? d;

  @Input('e', false, util.own)
  Object? e;
}

@Component(
  selector: 'app-root',
  template: '<sub-cmp a="2" b="x" c="y" d="z"/><p host><i labelled></i></p>',
  imports: [Sub, HostDir, Labelled],
)
class App {
  @ViewChild(Sub)
  Sub? sub;

  @ViewChild(HostDir)
  HostDir? host;
}

@Directive(selector: '[only-super]')
class OnlySuper extends Base {
  OnlySuper(super.service);
}
