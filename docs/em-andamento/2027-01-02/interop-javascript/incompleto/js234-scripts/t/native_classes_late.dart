// The class of an object of the browser comes with its first object, in a program
// without interop: the members of `Object` are the first use of each one here.
import 'dart:html';

Object element() => document.createElement('style');

String name(Object object) => '$object';

void main() {
  print(name(element()));
  final Object object = element();
  print('${object == element()} ${object == object} ${{object, object}.length}');
  print('${object.hashCode == object.hashCode} ${element().hashCode is int}');
  print(element().runtimeType == object.runtimeType);
  final text = element().toString;
  print(text());
  // The program has this class, and no object of it arrives.
  print('${object is VideoElement} ${object is StyleElement} ${object is Element}');
}
