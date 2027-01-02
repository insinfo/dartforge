import 'package:ngdart/angular.dart';
import 'k01_supertipo_por_alias.dart';

/// Um alias que põe `?` no parâmetro, com argumento anulável: `N<int?>` é
/// `Box<List<int?>>`.
typedef N<X> = Box<List<X?>>;

@Component(
  selector: 'k08-alias-anulavel-com-argumento-anulavel',
  template: '<p>{{valor}}</p><i *ngFor="let x of valor">{{x}}</i>',
  directives: [NgFor],
)
class K08AliasAnulavelComArgumentoAnulavel extends N<int?> {
  K08AliasAnulavelComArgumentoAnulavel() : super([1, null]);
}
