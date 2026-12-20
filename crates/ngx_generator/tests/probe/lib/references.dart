import 'package:ngx_next/core.dart';

import 'structural.dart';

@Directive(selector: '[named]', exportAs: 'named, other')
class Named implements OnDestroy {
  String value = '';
  @override
  void ngOnDestroy() {}
}

@Component(selector: 'ref-kid', template: '<ng-content />')
class RefKid {
  int value = 0;
}

@Component(
  selector: 'references-probe',
  imports: [Named, RefKid, When],
  template: r'''
<p #a #b named #c="named" #d="other">{{ a }}{{ c.value }}{{ d.value }}</p>
<ref-kid #kid named #n="named">{{ kid.value }}</ref-kid>
<ng-container #box named #m="named"></ng-container>
<ng-template #tpl named #t="named"><i #inner>{{ inner }}</i></ng-template>
<p *when="show" #wrapped>{{ wrapped }}</p>
<svg #svg><g #group></g></svg>
@if (show) { <b #late>{{ late }}</b> }
<p i18n>text <b #msg>{{ msg }}</b></p>
<p #$dollar></p>
<input #unused>
''',
)
class ReferencesProbe {
  bool show = true;
}
