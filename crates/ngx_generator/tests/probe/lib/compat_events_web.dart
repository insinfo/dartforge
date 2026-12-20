import 'package:ngx_next/compat/ngdart/angular.dart';
import 'package:web/web.dart' as web;

@Directive(selector: '[keys]', host: {'(keydown.enter)': r'go($event.key)', '(input)': r'go($event)'})
class Keys {
  @HostListener('click', [r'$event.target'])
  void go(Object? e) {}
  @HostListener('custom', [r'$event', r'$event.detail'])
  void custom(Object? e, Object? d) {}
  @HostListener('window:resize')
  void resized() {}
}

@Component(
  selector: 'compat-events-web',
  template: r'''
<i (click)="pick($event.target)" (keydown.enter)="pick($event.key)" (custom)="pick($event.detail)" (input)="pick($event)"></i>
<i (click)="pick" (mouseenter)="none" (drop)="pick($event.dataTransfer.files); none()" (wheel)="last = $event.deltaY"></i>
<i (submit)="typed" (focus)="$event.preventDefault()" (blur)="pick([$event, $event.x])"></i>
<i keys (window:scroll)="pick($event.type)"></i><input (change)="pick($event.target.value)">
''',
  directives: [Keys],
)
class CompatEventsWeb {
  Object? last;
  void pick(dynamic v) {}
  void typed(web.Event v) {}
  void none() {}
}
