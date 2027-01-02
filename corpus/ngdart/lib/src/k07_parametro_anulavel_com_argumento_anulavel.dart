import 'package:ngdart/angular.dart';

/// Sem alias: `Caixa7<T>` com `List<T?>` e `T = int?`; o elemento é `int?`.
class Caixa7<T> {
  List<T?> valor;
  Caixa7(this.valor);
}

@Component(
  selector: 'k07-parametro-anulavel-com-argumento-anulavel',
  template: '<p>{{valor}}</p><i *ngFor="let x of valor">{{x}}</i>',
  directives: [NgFor],
)
class K07ParametroAnulavelComArgumentoAnulavel extends Caixa7<int?> {
  K07ParametroAnulavelComArgumentoAnulavel() : super([1, null]);
}
