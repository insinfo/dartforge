import 'package:ngx_next/compat/ngdart/angular.dart';
import 'compat_immutable_base.dart';
import 'compat_immutable_base.dart' as base;

@Component(
  selector: 'compat-immutable',
  template: r'''
<i inputs [a]="mutable" [b]="fixed" [c]="nickname" [d]="named" [e]="overridden" [f]="describe"></i>
<i inputs [a]="mutable" [b]="Level.low" [c]="Level.all" [d]="Level.high" [e]="Level.values" [f]="Level.first"></i>
<i inputs [a]="Texts.mutable" [b]="Texts.title" [c]="Texts.computed" [d]="Texts.other" [e]="Texts.format" [f]="Inherits.title"></i>
<i inputs [a]="mutable" [b]="base.Level.low" [c]="base.Texts.mutable" [d]="base.Texts.title" [e]="Level.low.label" [f]="CompatImmutable.own"></i>
<i inputs [a]="mutable ?? fixed" [b]="fixed ?? named" [c]="'a' + nickname" [d]="'a' + fixed" e="x{{ mutable }}" f="x{{ named }}"></i>
''',
  directives: [Inputs],
  exports: [Level, Texts, Inherits, base.Level, base.Texts],
)
class CompatImmutable extends Parent with Named {
  static const own = 1;

  @override
  String get overridden => '';
}
