import 'package:ngdart/angular.dart';

/// Um campo herdado de `Box<T>` por um supertipo escrito com `typedef`: o tipo
/// de `valor` é o da expansão do alias (`List<int>`), não o argumento escrito
/// (`int`), e a interpolação vai por `interpolate0`.
class Box<T> {
  T valor;
  Box(this.valor);
}

typedef L<X> = Box<List<X>>;

@Component(
  selector: 'k01-supertipo-por-alias',
  template: '<p>{{valor}}</p>',
)
class K01SupertipoPorAlias extends L<int> {
  K01SupertipoPorAlias() : super([1, 2]);
}
