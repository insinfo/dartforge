// vm-wrong: the default value that a `super.x` takes is the constant of the parameter above, so the private symbol is that of the library that wrote it. The front end copies the expression and evaluates it in the library of the subclass: the VM 3.6.2 and 3.14.5, DDC and dart2js 3.14.5 print `false` where the two libraries differ. dart2js 3.6.2 prints the output expected here.
import 'base.dart';

class Outside extends Base {
  Outside([super.symbol]);
  Outside.named({super.symbol}) : super.named();
}

class Further extends Outside {
  Further([super.symbol]);
}

void main() {
  print(Base().isOwn);
  print(Inside().isOwn);
  print(Outside().isOwn);
  print(Outside.named().isOwn);
  print(Further().isOwn);
  print(identical(Outside().symbol, Base().symbol));
  print(Outside(#other).isOwn);
}
