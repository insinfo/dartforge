// A escrita composta usa o setter de uma biblioteca e lê a variável `final`,
// `const` ou `late final` de mesmo nome de outra. Com uma variável comum o nome
// seria ambíguo: ela já tem o seu setter.
import 'leitura.dart';
import 'leitura.dart' as p;
import 'escrita.dart';
import 'escrita.dart' as p;

void main() {
  once += 1;
  once++;
  print(once--);
  print(--once);
  fixed += 2;
  fixed++;
  print(fixed--);
  print(++fixed);
  ratio /= 2;
  print(ratio++);
  computed += 1;
  computed++;
  print(computed--);

  absent ??= 6;
  print(absent ??= 7);
  constAbsent ??= 6;
  print(constAbsent ??= 7);
  lateAbsent ??= 6;
  print(lateAbsent ??= 7);
  present ??= 6;
  print(present ??= 7);

  p.once += 10;
  print(p.once++);
  p.fixed -= 1;
  p.absent ??= 8;
  p.lateAbsent ??= 8;
  p.computed++;
  print(p.computed);
}
