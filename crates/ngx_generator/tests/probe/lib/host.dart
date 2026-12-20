import 'package:ngx_next/core.dart';

@Directive(
  selector: 'a[hosted]',
  host: {
    'role': 'link',
    'class': 'one two',
    'style': 'color: red',
    '[class.active]': 'active',
    '[style.width.px]': 'width',
    '[attr.href]': 'url',
    '[href]': 'url',
    '[tabindex]': 'active ? 0 : -1',
    '(click)': r'onClick($event); active = false',
    '(window:scroll)': 'onScroll()',
    '[attr.data-list]': '[width, 1]',
  },
)
class Hosted {
  bool active = false;
  int width = 0;
  String url = '';

  @HostBinding('class')
  Object? classes;

  @HostBinding('style')
  String get styles => '';

  @HostBinding('attr.title')
  String title = '';

  @HostBinding()
  String id = '';

  @HostListener('keydown', [r'$event'])
  void onKey(Object e) {}

  @HostListener('focus')
  void onFocus() {}

  void onClick(Object e) {}
  void onScroll() {}
}

@Component(selector: 'host-probe', template: '<a hosted>x</a>', imports: [Hosted], host: {'[innerHTML]': 'html'})
class HostProbe {
  String html = '';
}
