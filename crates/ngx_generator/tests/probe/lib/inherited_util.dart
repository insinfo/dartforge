import 'package:ngx_next/core.dart';

int twice(Object? v) => int.parse('$v') * 2;
int thrice(Object? v) => int.parse('$v') * 3;

@Injectable(providedIn: 'root')
class Service {
  final name = 'service';
}

abstract final class Transforms {
  static String upper(Object? v) => '$v'.toUpperCase();
}
