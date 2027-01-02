@JS()
library legacy;

import 'package:js/js.dart';

@JS('Holder')
class Holder {
  external Object? get list;
  external dynamic get anything;
  external Object? give();
  external Object? Function() get giver;
}

@JS('held')
external Holder get held;
@JS('made')
external Object? get made;
@JS('other')
external Object? other(String s);
@JS('other')
external dynamic otherDynamic(String s);
@JS('giver')
external Object? Function() get giver;
@JS('giver')
external Function get anyGiver;
