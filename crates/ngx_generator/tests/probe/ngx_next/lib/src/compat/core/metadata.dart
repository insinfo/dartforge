// The annotations that select the AngularDart dialect.

enum Visibility { local, all }

enum ChangeDetectionStrategy { checkAlways, onPush }

enum ViewEncapsulation { emulated, none }

class Directive {
  const Directive([Object? a, Object? b]);
}

class Component extends Directive {
  const Component([Object? a, Object? b]);
}

class ContentChildren {
  const ContentChildren([Object? a, Object? b]);
}

class ContentChild {
  const ContentChild([Object? a, Object? b]);
}

class ViewChildren {
  const ViewChildren([Object? a, Object? b]);
}

class ViewChild {
  const ViewChild([Object? a, Object? b]);
}

class Injectable {
  const Injectable();
}

class GenerateInjector {
  const GenerateInjector(this.providersOrModules);
  const factory GenerateInjector.fromModules(List<Object> modules) = GenerateInjector;
  final List<Object> providersOrModules;
}

abstract class AfterChanges {
  void ngAfterChanges();
}

class Typed<T extends Object> {
  const Typed({Object? on});
  const Typed.of(List<Object> typeArguments, {Object? on});
}
