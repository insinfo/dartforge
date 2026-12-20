import 'package:ngx_next/core.dart';

@Component(selector: 'less-probe', template: '', styleUrl: 'less_probe.less')
class LessProbe {}

@Component(selector: 'less-sibling', template: '', styleUrl: 'less_probe.css')
class LessSibling {}

@Component(selector: 'less-import', template: '', styles: ['@import "./less_probe.less";'])
class LessImport {}
