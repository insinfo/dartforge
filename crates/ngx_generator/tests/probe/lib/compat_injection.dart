// Dependency injection of the AngularDart dialect.
import 'package:ngx_next/compat/ngdart/angular.dart';

import 'compat_services.dart';
import 'compat_services.dart' as services show joinNames;

const summary = OpaqueToken<String>('summary');
const local = [ClassProvider(Local), ExistingProvider(Base, Local)];

abstract class Base {}

class Local implements Base {
  Local(this.injector, this.store);

  final Injector injector;
  final Store store;
}

@Injectable()
class Plain {
  Plain();
}

@Directive(selector: '[anchor]', providers: [ClassProvider(Plain)], visibility: Visibility.all)
class Anchor {
  Anchor(this.loader, this.element, this.template, this.container, @Attribute('kind') this.kind, @Optional() this.owner);

  final ComponentLoader loader;
  final ElementRef element;
  @Optional()
  final TemplateRef template;
  final ViewContainerRef container;
  final String? kind;
  final InjectionHost? owner;
}

@Component(
  selector: 'injection-host',
  template: '<template anchor kind="t"></template><i anchor></i>{{ store.name }}',
  directives: [Anchor],
  providers: [
    storeModule,
    local,
    FactoryProvider.forToken(summary, services.joinNames),
    ValueProvider.forToken(names, 'b'),
    Plain,
  ],
  viewProviders: [
    ClassProvider(Clock, useClass: SystemClock),
  ],
)
class InjectionHost {
  InjectionHost(this.store, @names this.all, @Inject(summary) this.text, @title this.name, this.injector, @Self() this.plain);

  final Store store;
  final List<String> all;
  final String text;
  final String name;
  final Injector injector;
  final Plain plain;
}

@GenerateInjector([storeModule, ClassProvider(Local), FactoryProvider.forToken(summary, services.joinNames)])
final InjectorFactory appInjector = throw UnimplementedError();

@GenerateInjector.fromModules([baseModule])
final InjectorFactory baseInjector = throw UnimplementedError();
