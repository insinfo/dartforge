// **************************************************************************
// Generator: AngularDart Compiler
// **************************************************************************

import 'k01_supertipo_por_alias.dart';
import 'package:ngdart/src/core/linker/views/component_view.dart' as import0;
import 'k01_supertipo_por_alias.dart' as import1;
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

final List<Object> styles$K01SupertipoPorAlias = const [];

class ViewK01SupertipoPorAlias0 extends import0.ComponentView<import1.K01SupertipoPorAlias> {
  final import2.TextBinding _textBinding_1 = import2.TextBinding();
  static import3.ComponentStyles? _componentStyles;
  ViewK01SupertipoPorAlias0(import4.View parentView, int parentIndex) : super(parentView, parentIndex, import5.ChangeDetectionCheckedState.checkAlways) {
    this.initComponentStyles();
    this.rootElement = import6.unsafeCast(import7.document.createElement('k01-supertipo-por-alias'));
  }
  static String? get _debugComponentUrl {
    return (import6.isDevMode ? 'asset:corpus_ngdart/lib/src/k01_supertipo_por_alias.dart' : null);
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
    this._textBinding_1.updateText(import9.interpolate0(_ctx.valor)) /* REF:asset:corpus_ngdart/lib/src/k01_supertipo_por_alias.dart:397:406 */;
  }

  static void _debugClearComponentStyles() {
    _componentStyles = null;
  }

  void initComponentStyles() {
    var styles = _componentStyles;
    if ((styles == null)) {
      _componentStyles = (styles = import3.ComponentStyles.unscoped(styles$K01SupertipoPorAlias, _debugComponentUrl));
      if (import6.isDevMode) {
        import3.ComponentStyles.debugOnClear(_debugClearComponentStyles);
      }
    }
    this.componentStyles = styles;
  }
}

const _K01SupertipoPorAliasNgFactory = ComponentFactory<import1.K01SupertipoPorAlias>('k01-supertipo-por-alias', viewFactory_K01SupertipoPorAliasHost0);
ComponentFactory<import1.K01SupertipoPorAlias> get K01SupertipoPorAliasNgFactory {
  return _K01SupertipoPorAliasNgFactory;
}

ComponentFactory<import1.K01SupertipoPorAlias> createK01SupertipoPorAliasFactory() {
  return ComponentFactory('k01-supertipo-por-alias', viewFactory_K01SupertipoPorAliasHost0);
}

final List<Object> styles$K01SupertipoPorAliasHost = const [];

class _ViewK01SupertipoPorAliasHost0 extends import11.HostView<import1.K01SupertipoPorAlias> {
  @override
  void build() {
    this.componentView = ViewK01SupertipoPorAlias0(this, 0);
    final _el_0 = this.componentView.rootElement;
    this.component = import1.K01SupertipoPorAlias();
    this.initRootNode(_el_0);
  }
}

import11.HostView<import1.K01SupertipoPorAlias> viewFactory_K01SupertipoPorAliasHost0() {
  return _ViewK01SupertipoPorAliasHost0();
}
