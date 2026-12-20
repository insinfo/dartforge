import 'package:ngx_next/core.dart';

import 'unregistered_lists.dart';
import 'unregistered_lists.dart' as lists;

@Injectable(providedIn: null)
class Own {}

@Injectable()
class Rooted {}

class Plain {}

@Component(selector: 'unregistered-a', template: '', providers: [Own, Rooted, Plain])
class UnregisteredA {}

@Component(selector: 'unregistered-b', template: '', providers: [allServices, Own], viewProviders: [lists.Far, ...moreServices])
class UnregisteredB {}

@Component(selector: 'unregistered-c', template: '', viewProviders: allServices)
class UnregisteredC {}

@Directive(selector: '[unregistered-d]', providers: [Provider(Own, useClass: Far), Rooted])
class UnregisteredD {}

@Directive(selector: '[unregistered-e]', providers: [
  [Far, [Far]],
  Own
])
class UnregisteredE {}
