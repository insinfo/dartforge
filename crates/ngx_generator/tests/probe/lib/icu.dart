import 'package:ngx_next/core.dart';

@Component(
  selector: 'icu-probe',
  template: r'''
{n, plural, =0 {none} =1 {one} other {{{ n }} <b>items</b> of {{ name }}}}
<p>{name, select, a {A} 10 {ten} 2 {two} other {O}}</p>
<p i18n="m|d@@only">{n, plural, =0 {none} other {many}}</p>
<p i18n>You have {n, plural, =0 {nothing} other {{{ n }} things}} and {name, select, a {A} other {B}}.</p>
<p i18n><b>{n, plural, =0 {x} other {y}}</b> {n, plural, =0 {x} other {y}}</p>
<p i18n>{n, plural, =0 {none} other {{name, select, a {deep <i title="t">A</i>} other {deep B}}}} end</p>
@if (n) { {n, plural, =0 {in a block} other {in a block too}} }
<div> {n, plural, =0 {spaces} other {around}} </div>
''',
)
class IcuProbe {
  int n = 0;
  String name = '';
}
