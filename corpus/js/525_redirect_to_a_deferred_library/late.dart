import 'main.dart';

class Far extends Named {
  Far(super.text);
  Far.counted(String text, {int count = 7}) : super('$text$count');
  factory Far.made(String text) => Far('made $text');
}

class FarBox<T> extends Box<T> {
  FarBox(super.value);
}
