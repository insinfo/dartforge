// A class that implements another has its own member where the other has a
// field: a getter that runs code, or a field that a mixin reads with `super`.
// The static type is the same, so what is known of the field holds only for the
// objects that have it (JS321).
import 'holders.dart' as holders;
import 'late_and_loops.dart' as late_and_loops;
import 'late_initializer.dart' as late_initializer;
import 'late_read.dart' as late_read;
import 'lists.dart' as lists;
import 'mixin_forms.dart' as mixin_forms;
import 'mixin_over_implementer.dart' as mixin_over_implementer;
import 'mixin_reads.dart' as mixin_reads;
import 'order.dart' as order;
import 'reads_twice.dart' as reads_twice;
import 'super_calls.dart' as super_calls;
import 'super_of_a_class.dart' as super_of_a_class;
import 'suspended.dart' as suspended;
import 'trusted_late.dart' as trusted_late;

Future<void> main() async {
  print('mixin_reads');
  mixin_reads.run();
  print('reads_twice');
  reads_twice.run();
  print('late_read');
  late_read.run();
  print('lists');
  lists.run();
  print('order');
  order.run();
  print('mixin_forms');
  mixin_forms.run();
  print('mixin_over_implementer');
  mixin_over_implementer.run();
  print('late_and_loops');
  late_and_loops.run();
  print('holders');
  holders.run();
  print('suspended');
  await suspended.run();
  print('trusted_late');
  trusted_late.run();
  print('super_calls');
  super_calls.run();
  print('late_initializer');
  late_initializer.run();
  print('super_of_a_class');
  await super_of_a_class.run();
}
