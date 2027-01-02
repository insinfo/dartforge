// **************************************************************************
// Generator: AngularDart Compiler
// **************************************************************************

import 'k04_alias_com_prefixo.dart';
import 'package:ngdart/src/core/linker/views/component_view.dart' as import0;
import 'k04_alias_com_prefixo.dart' as import1;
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

final List<Object> styles$K04AliasComPrefixo = const [];

class ViewK04AliasComPrefixo0 extends import0.ComponentView<import1.K04AliasComPrefixo> {
  final import2.TextBinding _textBinding_1 = import2.TextBinding();
  static import3.ComponentStyles? _componentStyles;
  ViewK04AliasComPrefixo0(import4.View parentView, int parentIndex) : super(parentView, parentIndex, import5.ChangeDetectionCheckedState.checkAlways) {
    this.initComponentStyles();
    this.rootElement = import6.unsafeCast(import7.document.createElement('k04-alias-com-prefixo'));
  }
  static String? get _debugComponentUrl {
    return (import6.isDevMode ? 'asset:corpus_ngdart/lib/src/k04_alias_com_prefixo.dart' : null);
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
    this._textBinding_1.updateText(import9.interpolate0(_ctx.valor)) /* REF:asset:corpus_ngdart/lib/src/k04_alias_com_prefixo.dart:217:226 */;
  }

  static void _debugClearComponentStyles() {
    _componentStyles = null;
  }

  void initComponentStyles() {
    var styles = _componentStyles;
    if ((styles == null)) {
      _componentStyles = (styles = import3.ComponentStyles.unscoped(styles$K04AliasComPrefixo, _debugComponentUrl));
      if (import6.isDevMode) {
        import3.ComponentStyles.debugOnClear(_debugClearComponentStyles);
      }
    }
    this.componentStyles = styles;
  }
}

const _K04AliasComPrefixoNgFactory = ComponentFactory<import1.K04AliasComPrefixo>('k04-alias-com-prefixo', viewFactory_K04AliasComPrefixoHost0);
ComponentFactory<import1.K04AliasComPrefixo> get K04AliasComPrefixoNgFactory {
  return _K04AliasComPrefixoNgFactory;
}

ComponentFactory<import1.K04AliasComPrefixo> createK04AliasComPrefixoFactory() {
  return ComponentFactory('k04-alias-com-prefixo', viewFactory_K04AliasComPrefixoHost0);
}

final List<Object> styles$K04AliasComPrefixoHost = const [];

class _ViewK04AliasComPrefixoHost0 extends import11.HostView<import1.K04AliasComPrefixo> {
  @override
  void build() {
    this.componentView = ViewK04AliasComPrefixo0(this, 0);
    final _el_0 = this.componentView.rootElement;
    this.component = import1.K04AliasComPrefixo();
    this.initRootNode(_el_0);
  }
}

import11.HostView<import1.K04AliasComPrefixo> viewFactory_K04AliasComPrefixoHost0() {
  return _ViewK04AliasComPrefixoHost0();
}
