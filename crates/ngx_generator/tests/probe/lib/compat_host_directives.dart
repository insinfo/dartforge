import 'package:ngx_next/compat/ngdart/angular.dart' as ng;
import 'package:ngx_next/core.dart';

import 'hosted.dart';
import 'transforms.dart';
import 'unregistered_lists.dart';

/// A component of the AngularDart dialect that uses host directives.
@ng.Component(
  selector: 'compat-host-directives',
  directives: [HostedKid, Outer, Upper, PlainKid],
  providers: [Far],
  template: r'''
    <hosted-kid [some]="n" name="x" [size]="n" outer><p outer [outerSize]="n"></p></hosted-kid>
    <plain-kid upper="a" [disabled]="n"></plain-kid>
    <template outer [shown]="n"><p upper></p></template>
  ''',
)
class CompatHostDirectives {
  dynamic n;
}

@Component(selector: 'uses-compat-injectable', template: '', providers: [CompatService])
class UsesCompatInjectable {}

@ng.Injectable()
class CompatService {}
