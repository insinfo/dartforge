import 'package:ngx_next/core.dart';

@Component(
  selector: 'elements-probe',
  template: '''
<!-- dropped -->
<h1 id="title" class="a b" data-x="1">Title &amp; &copy; &#169; 'quoted' \$5</h1>
<img src="a.png" alt=""><br>
<input disabled type="text" value="it's">
<svg viewBox="0 0 10 10"><g><circle cx="5" cy="5" r="4"/></g><a xlink:href="#x">x</a></svg>
<svg><ng-container><g></g></ng-container></svg><math><ng-container>m</ng-container></math>
<math><mi>x</mi></math>
<pre>
  keep
    this</pre>
<textarea>
 text </textarea>
<p>a&ngsp;b   c
   d</p>
<div ngNonBindable>{{ raw }} <b [x]="y">b</b> @if (x) { y }</div>
<ng-container><i>1</i><i>2</i></ng-container>
<table><tr><td>cell</td></tr></table>
''',
)
class ElementsProbe {}

@Component(selector: 'my-element', template: '')
class MyElement {}

@Component(selector: 'spaces-probe', template: ' <b> a </b>  <i> b </i> ', preserveWhitespaces: true)
class SpacesProbe {}
