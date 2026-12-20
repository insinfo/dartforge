import 'package:ngx_next/core.dart' hide Service;

/// Not the annotation.
class Service {
  const Service();
}

@Service()
class NotAService {}

@Directive(selector: '[shadowed-service]')
class ShadowedService {
  ShadowedService(this.service);
  final Service service;
}
