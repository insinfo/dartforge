import 'package:ngx_next/core.dart';

@Component(
  selector: 'icu-lines',
  template: '<p i18n>{\r\n  n, plural,\r\n =0 {none}\r\n other {some}}</p>{n, plural, =0 {a\r\nb} other {c}}',
)
class IcuLines {
  int n = 0;
}

@Component(selector: 'icu-lines-file', templateUrl: 'icu_lines.html')
class IcuLinesFile {
  int n = 0;
}
