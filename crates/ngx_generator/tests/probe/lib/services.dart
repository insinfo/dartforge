import 'package:ngx_next/core.dart';
import 'package:ngx_next/core.dart' as ng;

@Service()
class MyService {
  MyService();
}

@Service(factory: alternate)
class WithFactory {
  WithFactory();
  WithFactory.of(this.value);
  String value = '';
}

WithFactory alternate() => WithFactory.of('alternate');

@ng.Service(autoProvided: true, factory: WithStaticFactory.create)
class WithStaticFactory {
  WithStaticFactory._();

  static WithStaticFactory create() => WithStaticFactory._();
}

@Service(autoProvided: false, factory: null)
class NotProvided<T> {}

@Directive(selector: '[uses-service]')
class UsesService {
  UsesService(this.service);
  final MyService service;
}
