import 'types.dart';

int callable() => Callable(13)(2);
int number() => Number(14).plus(1);

List<Object?> constructors() => [
      Torn.two(),
      TornGeneric.first(['one']),
      TornNamed(),
      TornConstant.two(),
      TornAliased.two(),
      Target.two(),
      Box.empty().sides,
      Called.two(),
      Level.zero().next,
    ];
