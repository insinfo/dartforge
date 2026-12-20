import 'package:ngx_next/core.dart';

@Component(
  selector: 'style-files',
  template: '<style>i { background: url(files/dot.svg) }</style><b></b>',
  styleUrl: 'files/style_files.css',
  styles: [
    '''
b { background: url('files/dot.svg#a') no-repeat, url( "./files/dot.svg?b" ) }
@font-face { src: url(package:probe/files/letters.bin) format("woff2") }
/* url(files/dot.svg) */''',
    'u { a: url(files/missing.png); b: url(/root.png); c: url(#id); d: url(data:,); e: url(~icons/x) }',
  ],
)
class StyleFiles {}

@Component(
  selector: 'browser-imports',
  template: '',
  styles: ['@import url("//example.com/a.css") screen; @import "late.css"; b { top: 0 }'],
)
class BrowserImports {}
