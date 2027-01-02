import 'package:ngdart/angular.dart';
import 'k01_supertipo_por_alias.dart';

/// Um alias cru com limite anulável: `L6` é `Box<List<num?>>`.
typedef L6<X extends num?> = Box<List<X>>;

@Component(
  selector: 'k06-alias-cru-com-limite-anulavel',
  template: '<p>{{valor}}</p><i *ngFor="let x of valor">{{x}}</i>',
  directives: [NgFor],
)
class K06AliasCruComLimiteAnulavel extends L6 {
  K06AliasCruComLimiteAnulavel() : super([1, null]);
}
