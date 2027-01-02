import 'package:ngdart/angular.dart';
import 'k01_supertipo_por_alias.dart' as p;

/// O alias por um prefixo de import: `p.L<int>` é `Box<List<int>>`.
@Component(
  selector: 'k04-alias-com-prefixo',
  template: '<p>{{valor}}</p>',
)
class K04AliasComPrefixo extends p.L<int> {
  K04AliasComPrefixo() : super([1, 2]);
}
