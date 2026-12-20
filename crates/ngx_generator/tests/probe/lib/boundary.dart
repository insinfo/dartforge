import 'package:ngx_next/core.dart';

@Component(
  selector: 'boundary-probe',
  template: r'''
@boundary { <p>{{ risky() }}</p> } @error (when $error == 'x') { special } @error (let e = $error, again = $reset) {
  <button (click)="again()">{{ e }}</button>
}
@boundary { a } @error { b {{ $error }} }
@boundary { only }
''',
)
class BoundaryProbe {
  String risky() => '';
}
