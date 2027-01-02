import 'package:ngdart/angular.dart';
import 'k01_supertipo_por_alias.dart';

/// Um alias de alias: `L2<int>` é `Box<List<int>>`.
typedef L2<Y> = L<Y>;

@Component(
  selector: 'k02-alias-de-alias',
  template: '<p>{{valor}}</p>',
)
class K02AliasDeAlias extends L2<int> {
  K02AliasDeAlias() : super([1, 2]);
}
