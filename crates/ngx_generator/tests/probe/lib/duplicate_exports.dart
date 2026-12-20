import 'package:ngx_next/core.dart';

import 'hosted.dart';

@Directive(selector: '[same-a]', exportAs: 'same')
class SameA {
  int a = 0;
}

@Directive(selector: '[same-b]', exportAs: 'same, other', hostDirectives: [Hosted])
class SameB {
  int b = 0;
}

@Directive(exportAs: 'same, third')
class Hosted {
  int c = 0;
}

@Component(selector: 'same-c', exportAs: 'same', template: '', hostDirectives: [Hosted])
class SameC {
  int d = 0;
}

@Component(
  selector: 'duplicate-exports',
  imports: [SameA, SameB, SameC, HostedKid],
  template: r'''
    <p same-a same-b #x="same" #o="other" #t="third">{{ x.b }} {{ o }} {{ t }}</p>
    <p same-b same-a #y="same">{{ y }}</p>
    <same-c #z="same">{{ z.d }}</same-c>
    <same-c same-a #w="same">{{ w.a }}</same-c>
  ''',
)
class DuplicateExports {
  @ViewChild('x')
  Object? x;
  @ViewChild('w')
  Object? w;
  @ViewChildren('y, z')
  QueryList<Object?>? all;
}
