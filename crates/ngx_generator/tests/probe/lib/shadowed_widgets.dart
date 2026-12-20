import 'package:ngx_next/core.dart';
import 'shadowed_models.dart' show Item, Unrelated;
import 'shadowed_models.dart' as models;

part 'shadowed_part.dart';

@Component(selector: 'host-cmp', template: 'host {{ version.text }} {{ item.label }} {{ model.label }}')
class Host {
  Host(this.version);
  final Version version;
  @Input()
  Item item = Item();
  models.Item model = models.Item();
  Unrelated? unrelated;
}
