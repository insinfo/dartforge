import 'package:ngx_next/core.dart';

import 'children.dart';
import 'lazy.dart' show LazyBox, LazyPipe;

@Component(
  selector: 'defer-probe',
  imports: [ChildOne, LazyBox, LazyPipe],
  template: r'''
@defer { <child-one [on]="true" /> }
<button #btn>b</button>
@defer (on hover(btn), timer(1.5s); prefetch on idle(200); prefetch when ready) { <lazy-box /> {{ 'x' | lazy }} }
@placeholder (minimum 500ms) { <p>wait</p> } @loading (after 1s; minimum 10) { <i>..</i> } @error { <b>{{ n }}</b> }
@defer (on interaction; on viewport({rootMargin: '10px', threshold: [0, 1]}); when n > 1) { x } @placeholder { <u>p</u> }
@if (n) { @defer (on viewport(btn); on immediate) { <em #in>{{ n }}</em> } }
@defer (on hover(inside)) { y } @placeholder { <div><s #inside>s</s></div> }
@defer (hydrate on idle, hover; hydrate when ready; hydrate on viewport) { @defer { z } } @placeholder { - }
@defer (hydrate never) { w }
''',
)
class DeferProbe {
  bool ready = false;
  int n = 0;
}
