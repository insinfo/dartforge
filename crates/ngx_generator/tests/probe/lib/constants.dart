import 'package:ngx_next/core.dart';
import 'constants_base.dart' as names;
import 'constants_base.dart' show Names;

const changed = '${Names.title}Changed';
const hosts = {'class': 'a ' + names.prefix, '[title]': 'title'};

@Component(
  selector: names.card,
  template: '<b>{{ title }} {{ size() }}</b>',
  exportAs: 'a' 'card',
  styles: [...names.styles, 'i { color: blue }'],
  hostDirectives: names.composed,
)
class Card {
  @Input(Names.title)
  String title = '';
  final size = input(1, alias: 'card' + 'Size');
  @Output(changed)
  final renamed = EventEmitter<String>();
  @HostBinding('attr.${names.prefix}')
  String get attribute => title;
  @HostListener(names.click)
  void clicked() {}
  @HostListener('document:' + names.click, [r'$event'])
  void documentClicked(Object? e) {}
}

@Component(selector: Names.item, template: '<p>' 'item' '</p>', hostDirectives: [...names.composed])
class Item {}

@Component(selector: 'url-item', templateUrl: names.url, styles: names.styles)
class UrlItem {
  String name = 'url';
}

@Pipe(names.prefix)
class FxPipe {
  String transform(Object? value) => '<$value>';
}

@Component(
  selector: 'app-constants',
  template: r'<fx-card #c="acard" cardTitle="x" [cardSize]="2" (cardTitleChanged)="last = $event"/><fx-item/>{{ c.title | fx }}',
  imports: [Card, Item, FxPipe],
)
class AppConstants {
  String? last;
}
