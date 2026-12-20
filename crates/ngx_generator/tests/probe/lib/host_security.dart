import 'package:ngx_next/core.dart';

@Directive(
  selector: 'a[link]',
  host: {'[href]': 'v', '[attr.aria-label]': 'v', '[attr.title]': 'v'},
)
class Link {
  dynamic v;
}

@Directive(selector: 'img[any]', host: {'[src]': 'v', '[innerHTML]': 'v', '[style.background]': 'v'})
class AnyImage {
  dynamic v;
}

@Directive(selector: 'svg:a', host: {'[attr.xlink:href]': 'v'})
class SvgLink {
  dynamic v;
}
