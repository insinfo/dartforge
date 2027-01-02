import 'body.dart' as body;
import 'chain.dart' as chain;
import 'made.dart' as made;
import 'object.dart' as object;
import 'test.dart' as test;

List<(String, Object? Function())> get all => [
      ('made', () => made.use()),
      ('object', () => object.use(object.things)),
      ('body', () => [body.run(1, 2), body.P().text(1, more: 2), body.make(true)!.m(), body.make(true)!.k]),
      ('chain', () => [chain.Chain().up(), chain.Chain().chained(), chain.Chain.s(), chain.Chain.alone(), chain.Level.high.twice, chain.Level.values.length]),
      ('test', () => [test.isKind(test.Other(3)), test.asOther(test.Other(3)), test.shape(test.Kind(4)), test.guarded(() => throw test.Failure('a'))]),
    ];
