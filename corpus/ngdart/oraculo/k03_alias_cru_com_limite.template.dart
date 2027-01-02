// **************************************************************************
// Generator: AngularDart Compiler
// **************************************************************************

import 'k03_alias_cru_com_limite.dart';
import 'package:ngdart/src/core/linker/views/component_view.dart' as import0;
import 'k03_alias_cru_com_limite.dart' as import1;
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

final List<Object> styles$K03AliasCruComLimite = const [];

class ViewK03AliasCruComLimite0 extends import0.ComponentView<import1.K03AliasCruComLimite> {
  final import2.TextBinding _textBinding_1 = import2.TextBinding();
  static import3.ComponentStyles? _componentStyles;
  ViewK03AliasCruComLimite0(import4.View parentView, int parentIndex) : super(parentView, parentIndex, import5.ChangeDetectionCheckedState.checkAlways) {
    this.initComponentStyles();
    this.rootElement = import6.unsafeCast(import7.document.createElement('k03-alias-cru-com-limite'));
  }
  static String? get _debugComponentUrl {
    return (import6.isDevMode ? 'asset:corpus_ngdart/lib/src/k03_alias_cru_com_limite.dart' : null);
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
    this._textBinding_1.updateText(import9.interpolate0(_ctx.valor)) /* REF:asset:corpus_ngdart/lib/src/k03_alias_cru_com_limite.dart:268:277 */;
  }

  static void _debugClearComponentStyles() {
    _componentStyles = null;
  }

  void initComponentStyles() {
    var styles = _componentStyles;
    if ((styles == null)) {
      _componentStyles = (styles = import3.ComponentStyles.unscoped(styles$K03AliasCruComLimite, _debugComponentUrl));
      if (import6.isDevMode) {
        import3.ComponentStyles.debugOnClear(_debugClearComponentStyles);
      }
    }
    this.componentStyles = styles;
  }
}

const _K03AliasCruComLimiteNgFactory = ComponentFactory<import1.K03AliasCruComLimite>('k03-alias-cru-com-limite', viewFactory_K03AliasCruComLimiteHost0);
ComponentFactory<import1.K03AliasCruComLimite> get K03AliasCruComLimiteNgFactory {
  return _K03AliasCruComLimiteNgFactory;
}

ComponentFactory<import1.K03AliasCruComLimite> createK03AliasCruComLimiteFactory() {
  return ComponentFactory('k03-alias-cru-com-limite', viewFactory_K03AliasCruComLimiteHost0);
}

final List<Object> styles$K03AliasCruComLimiteHost = const [];

class _ViewK03AliasCruComLimiteHost0 extends import11.HostView<import1.K03AliasCruComLimite> {
  @override
  void build() {
    this.componentView = ViewK03AliasCruComLimite0(this, 0);
    final _el_0 = this.componentView.rootElement;
    this.component = import1.K03AliasCruComLimite();
    this.initRootNode(_el_0);
  }
}

import11.HostView<import1.K03AliasCruComLimite> viewFactory_K03AliasCruComLimiteHost0() {
  return _ViewK03AliasCruComLimiteHost0();
}
