import 'common.dart';

String farewell() => '${tag('second')} goodbye, only-in-part-second';

class Other extends Base {
  Other(super.value);
  @override
  String name() => 'Other';
  @override
  int factor() => 100;
}
