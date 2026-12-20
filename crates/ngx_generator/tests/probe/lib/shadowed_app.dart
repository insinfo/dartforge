import 'package:ngx_next/core.dart' hide Host, Version;
import 'shadowed_widgets.dart';

export 'shadowed_models.dart';

@Component(selector: 'shadowed-root', template: '<host-cmp [item]="item"/>', imports: [Host], providers: [Version, Item])
class ShadowedApp {
  ShadowedApp(this.item);
  final Item item;
}
