import 'package:ngx_next/core.dart';

class Service {}

@Component(selector: 'abstract-parent', template: 'x', animations: [1])
abstract class AbstractParent {
  AbstractParent(this.service);
  final Service service;
}

@Component(selector: 'abstract-child', template: 'y')
class AbstractChild extends AbstractParent {
  AbstractChild(super.service);
}

@Directive(selector: '[abstract]')
abstract class AbstractDirective {
  @Input()
  int i = 0;
}

@Injectable()
abstract class AbstractService {
  AbstractService(Service service);
}

@Injectable()
abstract class WithFactory {
  factory WithFactory(Service service) => throw service;
}

@Component(
  selector: 'abstract-user',
  imports: [AbstractParent, AbstractDirective],
  template: '<abstract-parent/><p abstract [i]="1"></p>',
)
class AbstractUser {}
