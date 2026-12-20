class OpaqueToken<T extends Object> {
  const OpaqueToken([String name = '']);
}

class MultiToken<T extends Object> extends OpaqueToken<List<T>> {
  const MultiToken([super.name]);
}

class Provider<T extends Object> {
  const Provider([Object? a, Object? b]);
}

class ClassProvider<T extends Object> extends Provider<T> {
  const ClassProvider(Type type, {Type? useClass});
  const ClassProvider.forToken(OpaqueToken<T> token, {Type? useClass});
}

class ExistingProvider<T extends Object> extends Provider<T> {
  const ExistingProvider(Type type, Object useExisting);
  const ExistingProvider.forToken(OpaqueToken<T> token, Object useExisting);
}

class FactoryProvider<T extends Object> extends Provider<T> {
  const FactoryProvider(Type type, Function useFactory, {List<Object>? deps});
  const FactoryProvider.forToken(OpaqueToken<T> token, Function useFactory, {List<Object>? deps});
}

class ValueProvider<T extends Object> extends Provider<T> {
  const ValueProvider(Type type, T useValue);
  const ValueProvider.forToken(OpaqueToken<T> token, T useValue);
}

class Module {
  const Module({List<Module>? include, List<Object>? provide});
}

typedef InjectorFactory = Injector Function(Injector parent);

abstract class Injector {
  const Injector();
}
