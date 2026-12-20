import 'package:ngx_next/core.dart';

const url = InjectionToken<String>('url');

@Injectable()
class Plain {}

@Injectable(providedIn: 'root')
class Service {
  Service(this.plain, @Inject(url) this.path, {@Optional() @SkipSelf() this.parent, required this.named});
  final Plain plain;
  final String path;
  final Service? parent;
  final Plain named;
}

@Injectable(providedIn: 'root', useFactory: makeMade)
class Made {}

Made makeMade() => Made();

@Injectable(providedIn: 'root', useExisting: Service)
abstract class Alias {}

@Component(
  selector: 'injection-probe',
  template: '',
  providers: [Plain, Provider(url, useValue: '/')],
  viewProviders: [Service],
  changeDetection: ChangeDetectionStrategy.onPush,
)
class InjectionProbe {
  InjectionProbe(this.service, @Self() @Optional() this.plain, @Host() this.other);
  final Service service;
  final Plain? plain;
  final Plain? other;
}

abstract class Base {
  Base(this.service);
  final Service service;
  int get answer => 42;
}

@Component(selector: 'derived-probe', template: '{{ answer }}')
class DerivedProbe extends Base {
  DerivedProbe(super.service);
  static int ignored = 0;
  final _hidden = 1;
  int get hidden => _hidden;
  set hidden(int v) {}
}
