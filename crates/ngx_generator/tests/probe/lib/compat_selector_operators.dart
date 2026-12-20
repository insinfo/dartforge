import 'package:ngx_next/compat/ngdart/angular.dart';

@Directive(selector: r'[fim$=z]')
class Fim {
  @HostBinding('title')
  String get title => 'x';
  @HostBinding('attr.href')
  String get href => 'x';
}

@Directive(selector: 'img[from^=a], a[word~=b]')
class Urls {
  @HostBinding('src')
  String src = '';
}

@Component(selector: r'a-c[fim$=z]', template: '<b fim="xz"></b>', directives: [Fim])
class Ac {}

@Component(selector: 'a-e:not([part|=c]).k[any*=d]', template: '<ng-content></ng-content>')
class Ae {}

@Component(
  selector: 'a-d',
  template: '<a-c fim="z"></a-c><b fim="y"></b><img from="ab"><a word="a b" fim="az"></a>'
      '<a-e class="k" any="xdx"></a-e>',
  directives: [Ac, Ae, Fim, Urls],
)
class Ad {}
