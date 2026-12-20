import 'package:ngx_next/core.dart';

@Directive(selector: '[data-ng-source-location]')
class Dir {}

// é 😀
@Component(
  selector: 'inline',
  imports: [Dir],
  template: '''
  <div>
    <span>
      @if (true) {
        <strong>Hello</strong>
      }
    </span>
    <i data-ng-source-location="pre-existing"></i>
    <ng-container><b *x i18n>\u{1F600}<u>a</u></b></ng-container>
    <svg><path/></svg>
  </div>
''',
)
class Inline {}

@Component(selector: 'external', templateUrl: 'warnings_probe.html')
class External {
  void run() {}
}
