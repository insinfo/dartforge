import 'body.dart' as body;
import 'chain.dart' as chain;
import 'made.dart' as made;
import 'object.dart' as object;
import 'test.dart' as test;

List<(String, Object? Function())> get all => [
      ('made', () => [
            for (final f in [
              made.ofField, made.ofLate, made.ofMethod, made.ofGetter, made.ofDefault,
              made.ofSuperclass, made.ofMixin, made.ofInitializer, made.ofFactory, made.ofConstant,
            ])
              f(),
          ]),
      ('object', () => object.use([object.things.last])),
      ('body', () => [body.helper(5), body.other(5), body.ofAlias(), body.ofAliasField(), body.make(false)!.k]),
      ('chain', () => [chain.Chain.s(), chain.Chain.v++, chain.Chain.v, chain.Chain.lazy, chain.Chain.fixed, chain.Level.start]),
      ('test', () => [<Object>['x', 1].where((o) => o is test.Kind).length, test.shape(1), test.guarded(() => throw 'b')]),
    ];
