import 'package:ngdart/angular.dart';
import 'k01_supertipo_por_alias.dart';

/// Um alias que não usa o parâmetro: `K<int>` é `Box<String>`, e a interpolação vai por `interpolateString0`.
typedef K<X> = Box<String>;

@Component(
  selector: 'k05-alias-que-ignora-o-parametro',
  template: '<p>{{valor}}</p>',
)
class K05AliasQueIgnoraOParametro extends K<int> {
  K05AliasQueIgnoraOParametro() : super('texto');
}
