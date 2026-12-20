// Uses a library whose URI has an escape.
import 'package:ngx_next/core.dart';

import 'spaced name.dart';

@Component(
  selector: 'spaced-user',
  template: '<spaced-cmp [value]="1" />@defer {<spaced-cmp />}',
  imports: [SpacedCmp],
)
class SpacedUser extends SpacedBase {}
