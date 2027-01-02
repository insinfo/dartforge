import 'package:ngdart/angular.dart';
import 'k01_supertipo_por_alias.dart';

/// Um alias cru: o argumento que falta é o limite, e `L3` é `Box<List<num>>`.
typedef L3<X extends num> = Box<List<X>>;

@Component(
  selector: 'k03-alias-cru-com-limite',
  template: '<p>{{valor}}</p>',
)
class K03AliasCruComLimite extends L3 {
  K03AliasCruComLimite() : super([1, 2]);
}
