// **************************************************************************
// Generator: AngularDart Compiler
// **************************************************************************

import 'k05_alias_que_ignora_o_parametro.dart';
import 'package:ngdart/src/core/linker/views/component_view.dart' as import0;
import 'k05_alias_que_ignora_o_parametro.dart' as import1;
import 'package:ngdart/src/runtime/text_binding.dart' as import2;
import 'package:ngdart/src/core/linker/style_encapsulation.dart' as import3;
import 'package:ngdart/src/core/linker/views/view.dart' as import4;
import 'package:ngdart/src/meta/change_detection_constants.dart' as import5;
import 'package:ngdart/src/utilities.dart' as import6;
import 'dart:html' as import7;
import 'package:ngdart/src/runtime/dom_helpers.dart' as import8;
import 'package:ngdart/src/runtime/interpolate.dart' as import9;
import 'package:ngdart/angular.dart';
import 'package:ngdart/src/core/linker/views/host_view.dart' as import11;

final List<Object> styles$K05AliasQueIgnoraOParametro = const [];

class ViewK05AliasQueIgnoraOParametro0 extends import0.ComponentView<import1.K05AliasQueIgnoraOParametro> {
  final import2.TextBinding _textBinding_1 = import2.TextBinding();
  static import3.ComponentStyles? _componentStyles;
  ViewK05AliasQueIgnoraOParametro0(import4.View parentView, int parentIndex) : super(parentView, parentIndex, import5.ChangeDetectionCheckedState.checkAlways) {
    this.initComponentStyles();
    this.rootElement = import6.unsafeCast(import7.document.createElement('k05-alias-que-ignora-o-parametro'));
  }
  static String? get _debugComponentUrl {
    return (import6.isDevMode ? 'asset:corpus_ngdart/lib/src/k05_alias_que_ignora_o_parametro.dart' : null);
  }

  @override
  void build() {
    final parentRenderNode = this.initViewRoot();
    final doc = import7.document;
    final _el_0 = import8.appendElement<import7.HtmlElement>(doc, parentRenderNode, 'p');
    _el_0.append(this._textBinding_1.element);
  }

  @override
  void detectChangesInternal() {
    final _ctx = this.ctx;
    this._textBinding_1.updateText(import9.interpolateString0(_ctx.valor)) /* REF:asset:corpus_ngdart/lib/src/k05_alias_que_ignora_o_parametro.dart:294:303 */;
  }

  static void _debugClearComponentStyles() {
    _componentStyles = null;
  }

  void initComponentStyles() {
    var styles = _componentStyles;
    if ((styles == null)) {
      _componentStyles = (styles = import3.ComponentStyles.unscoped(styles$K05AliasQueIgnoraOParametro, _debugComponentUrl));
      if (import6.isDevMode) {
        import3.ComponentStyles.debugOnClear(_debugClearComponentStyles);
      }
    }
    this.componentStyles = styles;
  }
}

const _K05AliasQueIgnoraOParametroNgFactory = ComponentFactory<import1.K05AliasQueIgnoraOParametro>('k05-alias-que-ignora-o-parametro', viewFactory_K05AliasQueIgnoraOParametroHost0);
ComponentFactory<import1.K05AliasQueIgnoraOParametro> get K05AliasQueIgnoraOParametroNgFactory {
  return _K05AliasQueIgnoraOParametroNgFactory;
}

ComponentFactory<import1.K05AliasQueIgnoraOParametro> createK05AliasQueIgnoraOParametroFactory() {
  return ComponentFactory('k05-alias-que-ignora-o-parametro', viewFactory_K05AliasQueIgnoraOParametroHost0);
}

final List<Object> styles$K05AliasQueIgnoraOParametroHost = const [];

class _ViewK05AliasQueIgnoraOParametroHost0 extends import11.HostView<import1.K05AliasQueIgnoraOParametro> {
  @override
  void build() {
    this.componentView = ViewK05AliasQueIgnoraOParametro0(this, 0);
    final _el_0 = this.componentView.rootElement;
    this.component = import1.K05AliasQueIgnoraOParametro();
    this.initRootNode(_el_0);
  }
}

import11.HostView<import1.K05AliasQueIgnoraOParametro> viewFactory_K05AliasQueIgnoraOParametroHost0() {
  return _ViewK05AliasQueIgnoraOParametroHost0();
}
