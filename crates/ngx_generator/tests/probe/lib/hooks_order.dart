import 'package:ngx_next/core.dart';

@Directive(selector: '[content]')
class ContentHook implements AfterContentInit {
  @override
  void ngAfterContentInit() {}
}

@Directive(selector: '[view]')
class ViewHook implements AfterViewInit {
  @override
  void ngAfterViewInit() {}
}

@Directive(selector: '[destroyed]')
class Destroyed implements OnDestroy {
  @override
  void ngOnDestroy() {}
}

class Parent {}

@Directive(selector: '[extended]')
class Extended extends Parent {}

@Component(selector: 'hook-kid', template: '<ng-content/>')
class HookKid implements AfterContentInit {
  @override
  void ngAfterContentInit() {}
}

@Component(selector: 'quiet-kid', template: '<ng-content/>')
class QuietKid {}

@Directive(selector: '[hosted-hook]', hostDirectives: [ViewHook])
class HostedHook implements AfterContentInit {
  @override
  void ngAfterContentInit() {}
}

@Component(selector: 'hosted-hook-kid', template: '<ng-content/>', hostDirectives: [ContentHook])
class HostedHookKid implements AfterViewInit {
  @override
  void ngAfterViewInit() {}
}

@Component(
  selector: 'hooks-order',
  imports: [ContentHook, ViewHook, Destroyed, Extended, HookKid, QuietKid, HostedHook, HostedHookKid],
  template: r'''
    <div content><p view></p></div>
    <div content><p></p><b><i extended></i></b></div>
    <div view content extended><hook-kid view></hook-kid></div>
    <hook-kid content><p view></p></hook-kid>
    <quiet-kid view destroyed><hook-kid></hook-kid></quiet-kid>
    <ng-container content><p content></p></ng-container>
    <ng-container content><p destroyed></p></ng-container>
    <ng-template content><p view></p></ng-template>
    <div content>@if (a) { <p view></p> }</div>
    <div hosted-hook><p view></p></div>
    <hosted-hook-kid hosted-hook><p hosted-hook></p></hosted-hook-kid>
    <div content i18n>a <b view>b</b></div>
    <div i18n>a <b content><i view>b</i></b></div>
    <ng-container content i18n>a <b view>b</b></ng-container>
  ''',
)
class HooksOrder {
  bool a = false;
}
