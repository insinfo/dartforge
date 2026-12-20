import 'package:ngx_next/core.dart';

@Pipe(name: 'upper')
class UpperPipe implements PipeTransform {
  String transform(String value) => value;
}

@Pipe(name: 'live', pure: false)
class LivePipe implements PipeTransform {
  LivePipe(this.service);
  final PipeService service;
  String transform(Object? value, [int a = 0, int b = 0]) => '';
}

@Pipe(name: 'many')
class ManyPipe {
  String transform(Object? v, int a, int b, int c, int d) => '';
}

@Injectable(providedIn: 'root')
class PipeService {}

@Component(
  selector: 'pipes-probe',
  imports: [UpperPipe, LivePipe, ManyPipe],
  template: '''
{{ name | upper }} {{ name | live }} {{ name | live: 1 : n }} {{ name | many: 1 : 2 : 3 : n }}
<p [title]="(name | upper) + '!'" [class.x]="(n | live) == 'x'"></p>
@for (c of (name | upper).split(''); track c) { {{ c | upper | live }} }
''',
)
class PipesProbe {
  String name = '';
  int n = 0;
}
