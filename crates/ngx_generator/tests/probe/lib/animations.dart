import 'package:ngx_next/core.dart';

@Component(
  selector: 'animations-probe',
  template: r'''
<p animate.enter="in" animate.leave="out">1</p>
<p [animate.enter]="name" [animate.leave]="name">2</p>
<p (animate.enter)="go($event)" (animate.leave)="go($event)">3</p>
<p [@box]="name" (@box.done)="go($event)">4</p>
''',
  host: {'animate.enter': 'host-in', '[animate.leave]': 'name'},
)
class AnimationsProbe {
  String name = '';
  void go(Object e) {}
}
