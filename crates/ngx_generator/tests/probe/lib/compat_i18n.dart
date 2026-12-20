// Messages in a template of the AngularDart dialect.
import 'package:ngx_next/compat/ngdart/angular.dart';

@Component(selector: 'i18n-slot', template: '<ng-content select="[i18n]"></ng-content>:<ng-content></ng-content>')
class I18nSlot {
  I18nSlot(@Attribute('label') this.attribute);

  final String? attribute;

  @Input()
  String? label;
}

@Component(
  selector: 'compat-i18n',
  template: '''
<p i18n>Hello <b>{{ name }}</b>
  and  bye</p>
<p i18n="meaning|description@@id" i18n-title title="A title"> x </p>
<div><template [ngIf]="ready"><i i18n>inside {{ name }}</i></template></div>
<p i18n>{count, plural, =0 {none} other {many}}</p>
<b *ngIf="ready" i18n="@@bold" i18n-title title="B {{ name }}">bold</b> <template [ngIf]="ready" i18n><u>u</u> {{ name }}</template>
<i18n-slot i18n-label label="L"><ng-content i18n select="h1"></ng-content><em i18n>e</em></i18n-slot>
<ng-container i18n>c <i> {{ name }} </i> </ng-container>
''',
  directives: [NgIf, I18nSlot],
)
class CompatI18n {
  String name = '';
  bool ready = true;
  int count = 0;
}
