import 'package:ngx_next/core.dart';

import 'hosted.dart' show HostedKid;
import 'hosted_lazy.dart';

@Component(
  selector: 'host-directives-defer',
  imports: [HostedKid, LazyDirective, EagerDirective],
  template: r'''
    @defer (on idle) {
      <hosted-kid name="a" [size]="1" lazy a="1"></hosted-kid>
      <p lazy [a]="n" eager></p>
    } @placeholder { <i eager></i> }
    @defer { <b lazy a="2"></b> }
  ''',
)
class HostDirectivesDefer {
  int n = 0;
}
