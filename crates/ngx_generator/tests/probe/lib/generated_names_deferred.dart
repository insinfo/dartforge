import 'package:ngx_next/core.dart';
import 'generated_names_base.dart';
import 'generated_names_lazy.dart';

@Component(
  selector: 'deferred-names',
  template: '{{ name }}@defer (on immediate) { <lazy-names/> }',
  imports: [LazyNames],
)
class DeferredNames extends NamesBase {}
