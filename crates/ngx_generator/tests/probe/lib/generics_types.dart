import 'package:ngx_next/core.dart';

@Injectable(providedIn: 'root')
class Service {
  final name = 'service';
}

class Missing {}

class Box<T> {
  Box(this.value);
  final T value;
}
