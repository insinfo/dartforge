import 'dart:async';

Future<void> main() async {
  final controller = StreamController<Object>()
    ..add('text')
    ..close();
  try {
    print(await controller.stream.cast<int>().first);
  } on TypeError {
    print('TypeError');
  }
}
