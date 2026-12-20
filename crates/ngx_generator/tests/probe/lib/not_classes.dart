import 'package:ngx_next/core.dart';

@Component(selector: 'a', template: '')
enum A { x }

@Directive(selector: '[a]')
mixin M {}

@Injectable()
extension type T(int value) {}

@Pipe('a')
extension E on int {}

@Pipe('a')
extension on int {}

class B {}

@Component(selector: 'a', template: '')
class C = B with M;

@Injectable()
mixin class Fine {}

@deprecated
enum D { x }
