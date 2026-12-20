import 'package:ngx_next/core.dart';

@Component(
  selector: 'styles-probe',
  template: '<style>i { color: var(--tint, red); }</style><b>x</b>',
  styleUrls: ['styles_probe.css'],
  styles: [
    ':host { display: block; } :host(.big) b { font-size: 2em } :host-context(.dark) b, b:hover { color: #fff; }',
    '@media (min-width: 10px) { a > b ~ i + u { top: 0 } } ::ng-deep .x { left: 0 }',
    '@keyframes spin { from { top: 0 } to { top: 1px } } b { animation: spin 1s ease-in, other 2s; animation-name: spin; }',
  ],
)
class StylesProbe {}

@Component(
  selector: 'global-styles-probe',
  template: '',
  styles: ['b { --size: 1px; width: var(--size) }'],
  encapsulation: ViewEncapsulation.none,
)
class GlobalStylesProbe {}

@Component(selector: 'empty-styles-probe', template: '', styles: ['  '])
class EmptyStylesProbe {}

@Component(selector: 'file-probe', templateUrl: 'file_probe.html')
class FileProbe {
  String name = '';
}
