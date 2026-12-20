// A library whose URI has an escape.
import 'package:ngx_next/compat/ngdart/angular.dart';

const int spacedDefault = 1;

int spacedTransform(Object? value) => spacedDefault;

@Component(
  selector: 'spaced-cmp',
  template: '<b [title]="title">{{ value }}</b>',
  styles: ['b { color: red; }'],
)
class SpacedCmp {
  String title = '';

  @Input()
  int value = spacedDefault;
}

class SpacedBase {
  @Input('size', false, spacedTransform)
  Object? size;
}
